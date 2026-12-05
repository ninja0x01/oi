use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use oi_api::{application, database, identity, sessions};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const TEST_PASSWORD: &str = "a disposable relationship test passphrase";

async fn account(pool: &PgPool, username: &str, visibility: &str, password_hash: &str) -> String {
    let email = format!("{username}@example.test");
    sqlx::query(
        "WITH created AS (
           INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
           VALUES ($1, $2, 'active', now()) RETURNING id
         )
         INSERT INTO profiles (user_id, username_normalized, visibility)
         SELECT id, $3, $4 FROM created",
    )
    .bind(&email)
    .bind(password_hash)
    .bind(username)
    .bind(visibility)
    .execute(pool)
    .await
    .unwrap();
    sessions::login(pool, &email, TEST_PASSWORD.to_owned(), None)
        .await
        .unwrap()
        .unwrap()
        .access_token
}

async fn request(
    api: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    status: StatusCode,
) -> Vec<u8> {
    let mut builder = Request::builder().method(method).uri(path);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let response = api
        .clone()
        .oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), status, "{method} {path}");
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    to_bytes(response.into_body(), 4096).await.unwrap().to_vec()
}

async fn follows(pool: &PgPool, follower: &str, target: &str) -> Option<bool> {
    sqlx::query_scalar(
        "SELECT f.accepted_at IS NOT NULL FROM profile_follows f
         JOIN profiles viewer ON viewer.user_id = f.follower_user_id
         JOIN profiles target ON target.user_id = f.followed_user_id
         WHERE viewer.username_normalized = $1 AND target.username_normalized = $2",
    )
    .bind(follower)
    .bind(target)
    .fetch_optional(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn follow_requests_preserve_ownership_privacy_and_blocks() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let private = account(&pool, "private.qa", "private", &hash).await;
    let public = account(&pool, "public.qa", "public", &hash).await;
    let stranger = account(&pool, "stranger.qa", "private", &hash).await;
    let ok = StatusCode::NO_CONTENT;
    let follow_private = "/api/v1/me/follows/private.qa";
    let follow_public = "/api/v1/me/follows/public.qa";
    let pending = "/api/v1/me/follow-requests";
    let decide_public = "/api/v1/me/follow-requests/public.qa";

    request(&api, "PUT", follow_private, None, StatusCode::UNAUTHORIZED).await;
    request(&api, "GET", pending, None, StatusCode::UNAUTHORIZED).await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/bad..name",
        Some(&public),
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert!(
        request(
            &api,
            "PUT",
            "/api/v1/me/follows/missing.qa",
            Some(&public),
            ok
        )
        .await
        .is_empty()
    );
    assert!(
        request(&api, "PUT", follow_public, Some(&public), ok)
            .await
            .is_empty()
    );
    assert_eq!(follows(&pool, "public.qa", "public.qa").await, None);

    request(&api, "PUT", follow_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, Some(true));

    tokio::join!(
        request(&api, "PUT", follow_private, Some(&public), ok),
        request(&api, "PUT", follow_private, Some(&public), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(false));
    let owner_page = request(&api, "GET", pending, Some(&private), StatusCode::OK).await;
    assert_eq!(
        serde_json::from_slice::<Value>(&owner_page).unwrap(),
        json!({"usernames":["public.qa"],"next_after":null})
    );
    let stranger_page = request(&api, "GET", pending, Some(&stranger), StatusCode::OK).await;
    assert_eq!(
        serde_json::from_slice::<Value>(&stranger_page).unwrap(),
        json!({"usernames":[],"next_after":null})
    );

    request(&api, "PUT", decide_public, Some(&stranger), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(false));
    request(&api, "DELETE", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    request(&api, "PUT", follow_private, Some(&public), ok).await;
    request(&api, "DELETE", follow_private, Some(&public), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    request(&api, "PUT", follow_private, Some(&public), ok).await;
    request(&api, "PUT", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(true));
    request(&api, "DELETE", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(true));
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/public.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);

    let block = "/api/v1/me/blocks/public.qa";
    tokio::join!(
        request(&api, "PUT", follow_private, Some(&public), ok),
        request(&api, "PUT", block, Some(&private), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);
    request(&api, "PUT", follow_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);
    request(&api, "DELETE", block, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);

    request(&api, "PUT", follow_private, Some(&public), ok).await;
    tokio::join!(
        request(&api, "PUT", decide_public, Some(&private), ok),
        request(&api, "PUT", block, Some(&private), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);

    request(
        &api,
        "GET",
        "/api/v1/me/follow-requests?after=bad..name",
        Some(&private),
        StatusCode::BAD_REQUEST,
    )
    .await;
    sqlx::query(
        "WITH new_users AS (
           INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
           SELECT 'follower.' || to_char(i,'FM00') || '@example.test', $1, 'active', now()
           FROM generate_series(1, 51) i RETURNING id, email_normalized
         ), new_profiles AS (
           INSERT INTO profiles (user_id, username_normalized)
           SELECT id, split_part(email_normalized, '@', 1) FROM new_users RETURNING user_id
         )
         INSERT INTO profile_follows (follower_user_id, followed_user_id)
         SELECT user_id, (SELECT user_id FROM profiles WHERE username_normalized = 'private.qa')
         FROM new_profiles",
    )
    .bind(&hash)
    .execute(&pool)
    .await
    .unwrap();
    let first = request(&api, "GET", pending, Some(&private), StatusCode::OK).await;
    let first: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(first["usernames"].as_array().unwrap().len(), 50);
    assert_eq!(first["next_after"], "follower.50");
    let last = request(
        &api,
        "GET",
        "/api/v1/me/follow-requests?after=follower.50",
        Some(&private),
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&last).unwrap(),
        json!({"usernames":["follower.51"],"next_after":null})
    );
}
