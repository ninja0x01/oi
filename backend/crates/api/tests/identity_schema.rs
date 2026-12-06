use axum::{
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use oi_api::{
    application, application_with_identity, database,
    email_delivery::{DeliveryError, VerificationEmailSender},
    email_outbox, registration, verification,
};
use sqlx::PgPool;
use std::{
    future::Future,
    net::SocketAddr,
    pin::Pin,
    sync::{Arc, Mutex},
};
use tower::ServiceExt;

#[derive(Clone, Default)]
struct CaptureMailer(Arc<Mutex<Vec<(String, String)>>>);

impl VerificationEmailSender for CaptureMailer {
    fn send_verification<'a>(
        &'a self,
        recipient: &'a str,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeliveryError>> + Send + 'a>> {
        let deliveries = Arc::clone(&self.0);
        let recipient = recipient.to_owned();
        let code = code.to_owned();
        Box::pin(async move {
            deliveries
                .lock()
                .expect("capture lock is available")
                .push((recipient, code));
            Ok(())
        })
    }
}

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

async fn apply_migrations(pool: &PgPool) {
    MIGRATOR.run(pool).await.expect("identity migrations apply");
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn identity_schema_enforces_uniqueness_and_privacy_defaults() {
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must point to a disposable PostgreSQL test database");
    let pool = database::connect_and_migrate(&database_url)
        .await
        .expect("database connects and startup migrations apply");
    apply_migrations(&pool).await;
    apply_migrations(&pool).await;

    let first_user_id: String = sqlx::query_scalar(
        "INSERT INTO app_users (email_normalized, password_hash) \
         VALUES ($1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$hash') RETURNING id::text",
    )
    .bind("person@example.com")
    .fetch_one(&pool)
    .await
    .expect("first user inserts");

    let duplicate_email = sqlx::query(
        "INSERT INTO app_users (email_normalized, password_hash) \
         VALUES ($1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$hash')",
    )
    .bind("person@example.com")
    .execute(&pool)
    .await;
    assert!(duplicate_email.is_err(), "email identity must be unique");

    sqlx::query("INSERT INTO profiles (user_id, username_normalized) VALUES ($1::uuid, $2)")
        .bind(&first_user_id)
        .bind("oi_creator")
        .execute(&pool)
        .await
        .expect("profile inserts");

    let visibility: String =
        sqlx::query_scalar("SELECT visibility FROM profiles WHERE user_id = $1::uuid")
            .bind(&first_user_id)
            .fetch_one(&pool)
            .await
            .expect("profile visibility is queryable");
    assert_eq!(
        visibility, "private",
        "new profiles must default to private"
    );

    let second_user_id: String = sqlx::query_scalar(
        "INSERT INTO app_users (email_normalized, password_hash) \
         VALUES ($1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$hash') RETURNING id::text",
    )
    .bind("second@example.com")
    .fetch_one(&pool)
    .await
    .expect("second user inserts");
    let duplicate_username =
        sqlx::query("INSERT INTO profiles (user_id, username_normalized) VALUES ($1::uuid, $2)")
            .bind(&second_user_id)
            .bind("oi_creator")
            .execute(&pool)
            .await;
    assert!(
        duplicate_username.is_err(),
        "username identity must be unique"
    );

    let pepper = [71_u8; 32];
    let challenge = verification::create_email_challenge(&pool, &second_user_id, &pepper)
        .await
        .expect("challenge is created with a keyed digest");
    let stored_digest: Vec<u8> =
        sqlx::query_scalar("SELECT code_digest FROM verification_challenges WHERE id = $1::uuid")
            .bind(&challenge.id)
            .fetch_one(&pool)
            .await
            .expect("challenge digest is stored");
    assert_ne!(stored_digest.as_slice(), challenge.code.as_bytes());

    let wrong_code = if challenge.code == "000000" {
        "000001"
    } else {
        "000000"
    };
    assert!(
        !verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &challenge.id,
            wrong_code,
            &pepper,
        )
        .await
        .expect("wrong code is processed"),
        "wrong code is rejected"
    );
    let activation_count = |user_id: String| {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM account_activation_events WHERE user_id = $1::uuid",
        )
        .bind(user_id)
        .fetch_one(&pool)
    };
    assert_eq!(activation_count(second_user_id.clone()).await.unwrap(), 0);
    assert!(
        verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &challenge.id,
            &challenge.code,
            &pepper,
        )
        .await
        .expect("correct code is processed"),
        "correct code verifies the account"
    );
    assert!(
        !verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &challenge.id,
            &challenge.code,
            &pepper,
        )
        .await
        .expect("replayed code is processed"),
        "consumed code cannot be replayed"
    );
    let account_status: String =
        sqlx::query_scalar("SELECT account_status FROM app_users WHERE id = $1::uuid")
            .bind(&second_user_id)
            .fetch_one(&pool)
            .await
            .expect("verified account state is queryable");
    assert_eq!(account_status, "active");
    assert_eq!(activation_count(second_user_id.clone()).await.unwrap(), 1);
    let activation_matches_verification: bool = sqlx::query_scalar(
        "SELECT e.activated_at = u.email_verified_at
         FROM account_activation_events e JOIN app_users u ON u.id = e.user_id
         WHERE u.id = $1::uuid",
    )
    .bind(&second_user_id)
    .fetch_one(&pool)
    .await
    .expect("activation event has the verification transaction timestamp");
    assert!(activation_matches_verification);

    let replaced = verification::create_email_challenge(&pool, &second_user_id, &pepper)
        .await
        .expect("first active challenge is created");
    let replacement = verification::create_email_challenge(&pool, &second_user_id, &pepper)
        .await
        .expect("new challenge replaces the previous active one");
    assert!(
        !verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &replaced.id,
            &replaced.code,
            &pepper,
        )
        .await
        .expect("replaced challenge is rejected"),
        "replaced challenge cannot verify the account"
    );
    assert!(
        verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &replacement.id,
            &replacement.code,
            &pepper,
        )
        .await
        .expect("replacement challenge is valid"),
        "only the replacement challenge is valid"
    );

    let limited = verification::create_email_challenge(&pool, &second_user_id, &pepper)
        .await
        .expect("new challenge is created");
    for _ in 0..5 {
        assert!(
            !verification::verify_email_challenge(
                &pool,
                &second_user_id,
                &limited.id,
                wrong_code,
                &pepper,
            )
            .await
            .expect("failed attempt is counted"),
            "wrong code is rejected"
        );
    }
    assert!(
        !verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &limited.id,
            &limited.code,
            &pepper,
        )
        .await
        .expect("exhausted challenge is rejected"),
        "challenge cannot succeed after the attempt limit"
    );

    let expired = verification::create_email_challenge(&pool, &second_user_id, &pepper)
        .await
        .expect("replacement challenge is created");
    sqlx::query(
        "UPDATE verification_challenges \
         SET created_at = now() - interval '2 minutes', \
             expires_at = now() - interval '1 second' \
         WHERE id = $1::uuid",
    )
    .bind(&expired.id)
    .execute(&pool)
    .await
    .expect("challenge can be expired for the test");
    assert!(
        !verification::verify_email_challenge(
            &pool,
            &second_user_id,
            &expired.id,
            &expired.code,
            &pepper,
        )
        .await
        .expect("expired challenge is rejected"),
        "expired code cannot verify an account"
    );

    let response = application(pool.clone())
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("readiness route responds");
    assert_eq!(response.status(), StatusCode::OK);

    let registered = registration::create_pending_account(
        &pool,
        " NewPerson@Example.com ",
        "New.Creator",
        "a long and sufficiently private passphrase".to_owned(),
        true,
        &pepper,
        &[42_u8; 32],
    )
    .await
    .expect("registration creates a pending user and challenge atomically");
    assert_eq!(registered.email_normalized, "newperson@example.com");
    assert_eq!(registered.username_normalized, "new.creator");
    let queued_code: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT encrypted_code FROM verification_email_outbox o \
         JOIN verification_challenges c ON c.id = o.challenge_id WHERE c.user_id = $1::uuid",
    )
    .bind(&registered.user_id)
    .fetch_optional(&pool)
    .await
    .expect("transactional email is queued");
    assert!(queued_code.is_some_and(|value| value.len() > 6));

    let registered_state: (String, String, bool) = sqlx::query_as(
        "SELECT u.account_status, p.visibility, u.age_16_plus_confirmed_at IS NOT NULL FROM app_users u \
         JOIN profiles p ON p.user_id = u.id WHERE u.id = $1::uuid",
    )
    .bind(&registered.user_id)
    .fetch_one(&pool)
    .await
    .expect("registered account and profile are available");
    assert_eq!(
        registered_state,
        ("pending_contact".into(), "private".into(), true)
    );

    let duplicate_email = registration::create_pending_account(
        &pool,
        "NEWPERSON@example.com",
        "another.name",
        "another long and sufficiently private passphrase".to_owned(),
        true,
        &pepper,
        &[42_u8; 32],
    )
    .await;
    assert!(matches!(
        duplicate_email,
        Err(registration::RegistrationError::Conflict)
    ));

    let duplicate_username = registration::create_pending_account(
        &pool,
        "different@example.com",
        "NEW.CREATOR",
        "another long and sufficiently private passphrase".to_owned(),
        true,
        &pepper,
        &[42_u8; 32],
    )
    .await;
    assert!(matches!(
        duplicate_username,
        Err(registration::RegistrationError::Conflict)
    ));

    sqlx::query(
        "DELETE FROM verification_email_outbox o \
         USING verification_challenges c \
         WHERE o.challenge_id = c.id AND c.user_id = $1::uuid",
    )
    .bind(&registered.user_id)
    .execute(&pool)
    .await
    .expect("unrelated fixture email is cleared before route delivery checks");

    let mailer = CaptureMailer::default();
    let api = application_with_identity(
        pool.clone(),
        Arc::<[u8]>::from(pepper.to_vec()),
        Arc::<[u8]>::from(vec![42_u8; 32]),
        Arc::<[u8]>::from(vec![43_u8; 32]),
    );
    let mut unconfirmed = serde_json::json!({
        "email": "unconfirmed@example.com",
        "username": "unconfirmed",
        "password": "a separate and sufficiently private passphrase"
    });
    for expected in [StatusCode::UNPROCESSABLE_ENTITY, StatusCode::BAD_REQUEST] {
        let response = api
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/register")
                    .header("content-type", "application/json")
                    .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                    .body(Body::from(unconfirmed.to_string()))
                    .unwrap(),
            )
            .await
            .expect("unconfirmed registration returns a validation error");
        assert_eq!(response.status(), expected);
        unconfirmed["confirms_age_16_plus"] = serde_json::json!(false);
    }
    let unconfirmed_user: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM app_users WHERE email_normalized = 'unconfirmed@example.com')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!unconfirmed_user);
    let register_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/register")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": "ApiPerson@Example.com",
                        "username": "Api.Person",
                        "password": "a separate and sufficiently private passphrase",
                        "confirms_age_16_plus": true
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("registration route responds");
    assert_eq!(register_response.status(), StatusCode::ACCEPTED);
    assert!(
        email_outbox::process_one(&pool, &mailer, &[42_u8; 32])
            .await
            .unwrap()
    );
    let register_body = to_bytes(register_response.into_body(), 4096)
        .await
        .expect("registration response is bounded");
    let register_text = String::from_utf8(register_body.to_vec()).unwrap();
    let deliveries = mailer.0.lock().expect("capture lock is available").clone();
    let (delivery_email, delivery_code) = deliveries.first().expect("verification email was sent");
    assert_eq!(delivery_email, "apiperson@example.com");
    assert!(
        !register_text.contains(delivery_code),
        "OTP must not be exposed in the HTTP response"
    );

    sqlx::query(
        "UPDATE verification_challenges SET created_at = now() - interval '31 seconds' \
         WHERE user_id = (SELECT id FROM app_users WHERE email_normalized = $1) \
           AND purpose = 'email_verify' AND consumed_at IS NULL",
    )
    .bind(delivery_email)
    .execute(&pool)
    .await
    .expect("test challenge is aged past the resend cooldown");
    let resend_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/verification/resend")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({ "email": delivery_email })).unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("resend route responds");
    assert_eq!(resend_response.status(), StatusCode::ACCEPTED);
    assert!(
        email_outbox::process_one(&pool, &mailer, &[42_u8; 32])
            .await
            .unwrap()
    );
    let _ = to_bytes(resend_response.into_body(), 4096)
        .await
        .expect("resend response is bounded");
    let deliveries = mailer.0.lock().expect("capture lock is available").clone();
    assert_eq!(
        deliveries.len(),
        2,
        "eligible resend delivers a replacement code"
    );
    let (_, replacement_code) = &deliveries[1];

    let throttled_resend = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/verification/resend")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({ "email": delivery_email })).unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("throttled resend route responds");
    assert_eq!(throttled_resend.status(), StatusCode::ACCEPTED);
    let _ = to_bytes(throttled_resend.into_body(), 4096)
        .await
        .expect("throttled response is bounded");
    assert_eq!(
        mailer.0.lock().expect("capture lock is available").len(),
        2,
        "cooldown prevents a second rapid resend"
    );

    let verify_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/verify-email")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "code": replacement_code
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("verification route responds");
    assert_eq!(verify_response.status(), StatusCode::ACCEPTED);
    let verify_body = to_bytes(verify_response.into_body(), 4096)
        .await
        .expect("verification response is bounded");
    let verify_text = String::from_utf8(verify_body.to_vec()).unwrap();
    assert!(!verify_text.contains(delivery_code));

    let invalid_login = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": "unknown@example.com",
                        "password": "a separate and sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("invalid login route responds");
    assert_eq!(invalid_login.status(), StatusCode::UNAUTHORIZED);

    let login_request = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/login")
        .header("content-type", "application/json")
        .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "email": delivery_email,
                "password": "a separate and sufficiently private passphrase",
                "device_label": "integration test"
            }))
            .unwrap(),
        ))
        .unwrap();
    let login_response = api
        .clone()
        .oneshot(login_request)
        .await
        .expect("login route responds");
    assert_eq!(login_response.status(), StatusCode::OK);
    assert_eq!(
        login_response.headers().get("cache-control").unwrap(),
        "no-store"
    );
    let login_body = to_bytes(login_response.into_body(), 4096)
        .await
        .expect("login response is bounded");
    let login_json: serde_json::Value = serde_json::from_slice(&login_body).unwrap();
    let first_access = login_json["session"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();
    let first_refresh = login_json["session"]["refresh_token"]
        .as_str()
        .unwrap()
        .to_owned();
    let first_session_id = login_json["session"]["session_id"]
        .as_str()
        .unwrap()
        .to_owned();

    let sessions_response = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/sessions")
                .header("authorization", format!("Bearer {first_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("authenticated device-session list responds");
    assert_eq!(sessions_response.status(), StatusCode::OK);
    let sessions_body = to_bytes(sessions_response.into_body(), 4096).await.unwrap();
    let sessions_json: serde_json::Value = serde_json::from_slice(&sessions_body).unwrap();
    assert_eq!(sessions_json["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(sessions_json["sessions"][0]["session_id"], first_session_id);
    assert_eq!(sessions_json["sessions"][0]["current"], true);

    let refresh_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/refresh")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "refresh_token": first_refresh
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("refresh route responds");
    assert_eq!(refresh_response.status(), StatusCode::OK);
    let refresh_body = to_bytes(refresh_response.into_body(), 4096).await.unwrap();
    let refresh_json: serde_json::Value = serde_json::from_slice(&refresh_body).unwrap();
    let rotated_access = refresh_json["session"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();
    let rotated_refresh = refresh_json["session"]["refresh_token"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(rotated_refresh, first_refresh);

    let replay_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/refresh")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "refresh_token": first_refresh
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("refresh replay route responds");
    assert_eq!(replay_response.status(), StatusCode::UNAUTHORIZED);
    let revoked_sessions = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/sessions")
                .header("authorization", format!("Bearer {rotated_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("reused token revokes its session family");
    assert_eq!(revoked_sessions.status(), StatusCode::UNAUTHORIZED);

    let login_again = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "password": "a separate and sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("second login route responds");
    assert_eq!(login_again.status(), StatusCode::OK);
    let login_again_body = to_bytes(login_again.into_body(), 4096).await.unwrap();
    let login_again_json: serde_json::Value = serde_json::from_slice(&login_again_body).unwrap();
    let final_access = login_again_json["session"]["access_token"]
        .as_str()
        .unwrap();
    let final_refresh = login_again_json["session"]["refresh_token"]
        .as_str()
        .unwrap();
    let second_device = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "password": "a separate and sufficiently private passphrase",
                        "device_label": "second device"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("second device login responds");
    assert_eq!(second_device.status(), StatusCode::OK);
    let second_device_body = to_bytes(second_device.into_body(), 4096).await.unwrap();
    let second_device_json: serde_json::Value =
        serde_json::from_slice(&second_device_body).unwrap();
    let second_device_session_id = second_device_json["session"]["session_id"]
        .as_str()
        .unwrap();
    let revoke_device = api
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/v1/auth/sessions/{second_device_session_id}"))
                .header("authorization", format!("Bearer {final_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("owner can revoke another device session");
    assert_eq!(revoke_device.status(), StatusCode::NO_CONTENT);
    let remaining_sessions = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/sessions")
                .header("authorization", format!("Bearer {final_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("revoked device disappears from active sessions");
    let remaining_body = to_bytes(remaining_sessions.into_body(), 4096)
        .await
        .unwrap();
    let remaining_json: serde_json::Value = serde_json::from_slice(&remaining_body).unwrap();
    assert_eq!(remaining_json["sessions"].as_array().unwrap().len(), 1);
    let logout_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/logout")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "refresh_token": final_refresh
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("logout route responds");
    assert_eq!(logout_response.status(), StatusCode::NO_CONTENT);
    let logged_out_sessions = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/sessions")
                .header("authorization", format!("Bearer {final_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("logout revokes the active session");
    assert_eq!(logged_out_sessions.status(), StatusCode::UNAUTHORIZED);

    // Pin the existing verification counter in this disposable database so a
    // wall-clock minute rollover cannot reset the counter during the exercise.
    let counter = sqlx::query(
        "UPDATE identity_rate_limits
         SET window_started_at = now() + interval '1 hour'
         WHERE scope = 'verify_email' AND request_count = 1",
    )
    .execute(&pool)
    .await
    .expect("verification rate counter exists");
    assert_eq!(counter.rows_affected(), 1);

    for _ in 0..19 {
        let limited_request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/verify-email")
            .header("content-type", "application/json")
            .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
            .body(Body::from(
                serde_json::to_vec(&serde_json::json!({
                    "email": "unknown@example.com",
                    "code": "000000"
                }))
                .unwrap(),
            ))
            .unwrap();
        let response = api
            .clone()
            .oneshot(limited_request)
            .await
            .expect("within-limit verification request responds");
        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }
    let over_limit_request = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/verify-email")
        .header("content-type", "application/json")
        .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "email": "unknown@example.com",
                "code": "000000"
            }))
            .unwrap(),
        ))
        .unwrap();
    let rate_limited = api
        .clone()
        .oneshot(over_limit_request)
        .await
        .expect("over-limit verification request responds");
    assert_eq!(rate_limited.status(), StatusCode::TOO_MANY_REQUESTS);

    let pre_reset_login = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "password": "a separate and sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("pre-reset session can be created");
    assert_eq!(pre_reset_login.status(), StatusCode::OK);
    let pre_reset_body = to_bytes(pre_reset_login.into_body(), 4096).await.unwrap();
    let pre_reset_json: serde_json::Value = serde_json::from_slice(&pre_reset_body).unwrap();
    let pre_reset_access = pre_reset_json["session"]["access_token"]
        .as_str()
        .unwrap()
        .to_owned();

    let unknown_reset = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/password-reset")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": "unknown@example.com"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("unknown reset request responds generically");
    let known_reset = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/password-reset")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("known reset request responds generically");
    assert_eq!(unknown_reset.status(), StatusCode::ACCEPTED);
    assert_eq!(known_reset.status(), StatusCode::ACCEPTED);
    let unknown_reset_body = to_bytes(unknown_reset.into_body(), 4096).await.unwrap();
    let known_reset_body = to_bytes(known_reset.into_body(), 4096).await.unwrap();
    assert_eq!(unknown_reset_body, known_reset_body);
    assert!(
        email_outbox::process_one(&pool, &mailer, &[42_u8; 32])
            .await
            .unwrap()
    );
    let reset_deliveries = mailer.0.lock().expect("capture lock is available").clone();
    let reset_code = reset_deliveries.last().unwrap().1.clone();

    let reset_response = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/password-reset/confirm")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "code": reset_code,
                        "new_password": "a newly chosen sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("password reset confirmation responds");
    assert_eq!(reset_response.status(), StatusCode::ACCEPTED);
    let reset_body = to_bytes(reset_response.into_body(), 4096).await.unwrap();
    assert!(
        !String::from_utf8(reset_body.to_vec())
            .unwrap()
            .contains(&reset_code)
    );
    let replayed_reset = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/password-reset/confirm")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "code": reset_code,
                        "new_password": "a different and sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("replayed password-reset code has a generic response");
    assert_eq!(replayed_reset.status(), StatusCode::ACCEPTED);
    let stale_session = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/sessions")
                .header("authorization", format!("Bearer {pre_reset_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("password reset revokes sessions");
    assert_eq!(stale_session.status(), StatusCode::UNAUTHORIZED);

    let old_password_login = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "password": "a separate and sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("old password no longer authenticates");
    assert_eq!(old_password_login.status(), StatusCode::UNAUTHORIZED);
    let new_password_login = api
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": delivery_email,
                        "password": "a newly chosen sufficiently private passphrase"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("new password authenticates");
    assert_eq!(new_password_login.status(), StatusCode::OK);
    let login_body = to_bytes(new_password_login.into_body(), 4096)
        .await
        .expect("new login response is bounded");
    let login_json: serde_json::Value = serde_json::from_slice(&login_body).unwrap();
    let profile_access = login_json["session"]["access_token"]
        .as_str()
        .expect("login includes an access token");

    let own_profile = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/me/profile")
                .header("authorization", format!("Bearer {profile_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("authenticated profile read responds");
    assert_eq!(own_profile.status(), StatusCode::OK);
    let profile_body = to_bytes(own_profile.into_body(), 4096).await.unwrap();
    let profile_json: serde_json::Value = serde_json::from_slice(&profile_body).unwrap();
    assert_eq!(profile_json["profile"]["username"], "api.person");
    assert_eq!(profile_json["profile"]["visibility"], "private");

    let viewer_password = "a disposable viewer passphrase";
    let viewer_id: String = sqlx::query_scalar(
        "INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
         VALUES ('viewer@example.test', $1, 'active', now()) RETURNING id::text",
    )
    .bind(oi_api::identity::hash_password(viewer_password).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO profiles (user_id, username_normalized, visibility)
         VALUES ($1::uuid, 'public.viewer', 'public')",
    )
    .bind(&viewer_id)
    .execute(&pool)
    .await
    .unwrap();
    let viewer_access = oi_api::sessions::login(
        &pool,
        "viewer@example.test",
        viewer_password.to_owned(),
        None,
    )
    .await
    .unwrap()
    .unwrap()
    .access_token;

    let call_profile = |method: &str, path: &str, token: Option<&str>| {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        api.clone().oneshot(request.body(Body::empty()).unwrap())
    };
    let owner_public_path = "/api/v1/profiles/api.person";
    let viewer_public_path = "/api/v1/profiles/public.viewer";
    assert_eq!(
        call_profile("GET", owner_public_path, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );

    let profile_update = api
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v1/me/profile")
                .header("authorization", format!("Bearer {profile_access}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "display_name": "API Person",
                        "biography": "A small profile bio",
                        "visibility": "public"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("profile update responds");
    assert_eq!(profile_update.status(), StatusCode::OK);
    let updated_body = to_bytes(profile_update.into_body(), 4096).await.unwrap();
    let updated_json: serde_json::Value = serde_json::from_slice(&updated_body).unwrap();
    assert_eq!(updated_json["profile"]["display_name"], "API Person");
    assert_eq!(updated_json["profile"]["visibility"], "public");

    assert_eq!(
        call_profile("GET", owner_public_path, None)
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let public_profile = call_profile("GET", "/api/v1/profiles/API.Person", Some(&viewer_access))
        .await
        .unwrap();
    assert_eq!(public_profile.status(), StatusCode::OK);
    assert_eq!(public_profile.headers()["cache-control"], "no-store");
    let public_json: serde_json::Value =
        serde_json::from_slice(&to_bytes(public_profile.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(
        public_json,
        serde_json::json!({
            "username": "api.person",
            "display_name": "API Person",
            "biography": "A small profile bio",
            "is_self": false,
            "follow_accepted": null
        })
    );

    let block_viewer = "/api/v1/me/blocks/public.viewer";
    let block_owner = "/api/v1/me/blocks/api.person";
    let block_list = "/api/v1/me/blocks";
    let block_page = |response: axum::response::Response| async move {
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["cache-control"], "no-store");
        let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
    };
    assert_eq!(
        call_profile("GET", block_list, None)
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call_profile("PUT", block_viewer, None)
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    for _ in 0..2 {
        assert_eq!(
            call_profile("PUT", block_viewer, Some(profile_access))
                .await
                .unwrap()
                .status(),
            StatusCode::NO_CONTENT
        );
    }
    let own_blocks = block_page(
        call_profile("GET", block_list, Some(profile_access))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(
        own_blocks,
        serde_json::json!({"usernames":["public.viewer"],"next_after":null})
    );
    let incoming_only = block_page(
        call_profile("GET", block_list, Some(&viewer_access))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(incoming_only["usernames"], serde_json::json!([]));
    sqlx::query("UPDATE profiles SET visibility = 'private' WHERE user_id = $1::uuid")
        .bind(&viewer_id)
        .execute(&pool)
        .await
        .unwrap();
    let private_block = block_page(
        call_profile("GET", block_list, Some(profile_access))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(private_block["usernames"], serde_json::json!([]));
    sqlx::query("UPDATE profiles SET visibility = 'public' WHERE user_id = $1::uuid")
        .bind(&viewer_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        call_profile("PUT", block_owner, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
    let reciprocal = block_page(
        call_profile("GET", block_list, Some(profile_access))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(reciprocal["usernames"], serde_json::json!([]));
    assert_eq!(
        call_profile("GET", viewer_public_path, Some(profile_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call_profile("GET", owner_public_path, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call_profile("DELETE", block_owner, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call_profile("GET", owner_public_path, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call_profile("DELETE", block_viewer, Some(profile_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call_profile("GET", owner_public_path, Some(&viewer_access))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        call_profile(
            "PUT",
            "/api/v1/me/blocks/missing.profile",
            Some(profile_access)
        )
        .await
        .unwrap()
        .status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call_profile(
            "GET",
            "/api/v1/profiles/missing.profile",
            Some(&viewer_access)
        )
        .await
        .unwrap()
        .status(),
        StatusCode::NOT_FOUND
    );
    sqlx::query(
        "WITH users AS (
            INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
            SELECT 'qapage' || lpad(i::text, 2, '0') || '@example.test',
                   (SELECT password_hash FROM app_users WHERE id = $1::uuid), 'active', now()
            FROM generate_series(1, 51) AS i RETURNING id, email_normalized
         ), public_profiles AS (
            INSERT INTO profiles (user_id, username_normalized, visibility)
            SELECT id, split_part(email_normalized, '@', 1), 'public' FROM users RETURNING user_id
         )
         INSERT INTO profile_blocks (blocker_user_id, blocked_user_id)
         SELECT (SELECT user_id FROM profiles WHERE username_normalized = 'api.person'), user_id
         FROM public_profiles",
    ).bind(&viewer_id).execute(&pool).await.unwrap();
    let first_page = block_page(
        call_profile("GET", block_list, Some(profile_access))
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(first_page["usernames"].as_array().unwrap().len(), 50);
    assert_eq!(first_page["next_after"], "qapage50");
    let last_page = block_page(
        call_profile(
            "GET",
            "/api/v1/me/blocks?after=qapage50",
            Some(profile_access),
        )
        .await
        .unwrap(),
    )
    .await;
    assert_eq!(
        last_page,
        serde_json::json!({"usernames":["qapage51"],"next_after":null})
    );
    sqlx::query("UPDATE app_users SET account_status = 'suspended' WHERE id = $1::uuid")
        .bind(&viewer_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        call_profile("GET", viewer_public_path, Some(profile_access))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );

    let invalid_profile = api
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v1/me/profile")
                .header("authorization", format!("Bearer {profile_access}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "display_name": "API Person",
                        "biography": "",
                        "visibility": "friends"
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("invalid visibility responds");
    assert_eq!(invalid_profile.status(), StatusCode::BAD_REQUEST);

    let stale_profile = api
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/me/profile")
                .header("authorization", format!("Bearer {pre_reset_access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("revoked access token cannot read profile");
    assert_eq!(stale_profile.status(), StatusCode::UNAUTHORIZED);

    let duplicate_response = api
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/register")
                .header("content-type", "application/json")
                .extension(ConnectInfo("127.0.0.1:3000".parse::<SocketAddr>().unwrap()))
                .body(Body::from(
                    serde_json::to_vec(&serde_json::json!({
                        "email": "apiperson@example.com",
                        "username": "different.handle",
                        "password": "another sufficiently private long passphrase",
                        "confirms_age_16_plus": true
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .expect("duplicate registration route responds");
    assert_eq!(duplicate_response.status(), StatusCode::ACCEPTED);
    let duplicate_body = to_bytes(duplicate_response.into_body(), 4096)
        .await
        .expect("duplicate response is bounded");
    assert_eq!(duplicate_body.as_ref(), register_text.as_bytes());

    pool.close().await;
}
