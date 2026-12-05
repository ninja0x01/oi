pub mod database;
pub mod email_delivery;
pub mod email_outbox;
pub mod identity;
pub mod profile;
pub mod rate_limit;
pub mod registration;
pub mod sessions;
pub mod verification;

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State},
    http::{
        HeaderMap, HeaderValue, Request, StatusCode,
        header::{AUTHORIZATION, CACHE_CONTROL},
    },
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::net::SocketAddr;

use crate::{
    registration::{RegistrationError, create_pending_account},
    verification::{resend_pending_email_challenge, verify_email_code},
};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    otp_pepper: Option<Arc<[u8]>>,
    outbox_key: Option<Arc<[u8]>>,
    rate_limit_key: Option<Arc<[u8]>>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn readiness(State(state): State<AppState>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => StatusCode::OK,
        Err(_) => {
            tracing::warn!("database readiness query failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

pub fn application(pool: PgPool) -> Router {
    application_with_state(AppState {
        pool,
        otp_pepper: None,
        outbox_key: None,
        rate_limit_key: None,
    })
}

pub fn application_with_identity(
    pool: PgPool,
    otp_pepper: Arc<[u8]>,
    outbox_key: Arc<[u8]>,
    rate_limit_key: Arc<[u8]>,
) -> Router {
    application_with_state(AppState {
        pool,
        otp_pepper: Some(otp_pepper),
        outbox_key: Some(outbox_key),
        rate_limit_key: Some(rate_limit_key),
    })
}

fn application_with_state(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/readyz", get(readiness))
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/refresh", post(refresh_session))
        .route("/api/v1/auth/logout", post(logout_session))
        .route("/api/v1/auth/password-reset", post(request_password_reset))
        .route(
            "/api/v1/auth/password-reset/confirm",
            post(confirm_password_reset),
        )
        .route("/api/v1/auth/sessions", get(list_device_sessions))
        .route(
            "/api/v1/me/profile",
            get(get_own_profile).put(update_own_profile),
        )
        .route("/api/v1/profiles/{username}", get(get_public_profile))
        .route("/api/v1/me/blocks", get(list_blocks))
        .route(
            "/api/v1/me/blocks/{username}",
            put(block_profile).delete(unblock_profile),
        )
        .route(
            "/api/v1/auth/sessions/{session_id}",
            delete(revoke_device_session),
        )
        .route("/api/v1/auth/verify-email", post(verify_email))
        .route(
            "/api/v1/auth/verification/resend",
            post(resend_verification),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn(no_store))
        .with_state(state)
}

async fn no_store(request: Request<axum::body::Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[derive(Deserialize)]
struct RegisterRequest {
    email: String,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct VerifyEmailRequest {
    email: String,
    code: String,
}

#[derive(Deserialize)]
struct ResendVerificationRequest {
    email: String,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
    device_label: Option<String>,
}

#[derive(Deserialize)]
struct TokenRequest {
    refresh_token: String,
}

#[derive(Deserialize)]
struct PasswordResetRequest {
    email: String,
}

#[derive(Deserialize)]
struct PasswordResetConfirmRequest {
    email: String,
    code: String,
    new_password: String,
}

#[derive(Deserialize)]
struct UpdateProfileRequest {
    display_name: String,
    biography: String,
    visibility: String,
}

#[derive(Serialize)]
struct ProfileResponse {
    profile: profile::Profile,
}

#[derive(Serialize)]
struct SessionResponse {
    message: &'static str,
    session: Option<sessions::SessionCredentials>,
}

#[derive(Serialize)]
struct DeviceSessionsResponse {
    sessions: Vec<sessions::DeviceSession>,
}

#[derive(Serialize)]
struct AuthResponse {
    message: &'static str,
}

const GENERIC_REGISTRATION_MESSAGE: &str =
    "If the details can be registered, an email with next steps will be sent.";
const GENERIC_VERIFICATION_MESSAGE: &str =
    "If the account and code are valid, email verification is complete.";
const GENERIC_PASSWORD_RESET_MESSAGE: &str =
    "If the account and code are eligible, the requested action is complete.";

async fn register(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<RegisterRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };
    let Some(outbox_key) = state.outbox_key else {
        return service_unavailable();
    };
    let Some(rate_key) = state.rate_limit_key else {
        return service_unavailable();
    };
    match rate_limit::check(&state.pool, peer.ip(), "register", &rate_key, 5, 600).await {
        Ok(true) => {}
        Ok(false) => return too_many_requests(),
        Err(_) => {
            tracing::warn!("registration rate limit check failed");
            return service_unavailable();
        }
    }

    match create_pending_account(
        &state.pool,
        &request.email,
        &request.username,
        request.password,
        &pepper,
        &outbox_key,
    )
    .await
    {
        Ok(_account) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Err(RegistrationError::Conflict) => {
            generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE)
        }
        Err(RegistrationError::InvalidInput(_)) => {
            generic_response(StatusCode::BAD_REQUEST, "Invalid registration request.")
        }
        Err(_) => {
            tracing::error!("account registration failed");
            service_unavailable()
        }
    }
}

async fn login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<LoginRequest>,
) -> (StatusCode, Json<SessionResponse>) {
    let Some(rate_key) = state.rate_limit_key else {
        return auth_failure(StatusCode::SERVICE_UNAVAILABLE);
    };
    match rate_limit::check(&state.pool, peer.ip(), "login", &rate_key, 10, 60).await {
        Ok(true) => {}
        Ok(false) => return auth_failure(StatusCode::TOO_MANY_REQUESTS),
        Err(_) => {
            tracing::warn!("login rate limit check failed");
            return auth_failure(StatusCode::SERVICE_UNAVAILABLE);
        }
    }
    match sessions::login(
        &state.pool,
        &request.email,
        request.password,
        request.device_label.as_deref(),
    )
    .await
    {
        Ok(Some(session)) => (
            StatusCode::OK,
            Json(SessionResponse {
                message: "Signed in.",
                session: Some(session),
            }),
        ),
        Ok(None) => auth_failure(StatusCode::UNAUTHORIZED),
        Err(_) => {
            tracing::warn!("login service failed");
            auth_failure(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}

async fn refresh_session(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<TokenRequest>,
) -> (StatusCode, Json<SessionResponse>) {
    let Some(rate_key) = state.rate_limit_key else {
        return auth_failure(StatusCode::SERVICE_UNAVAILABLE);
    };
    match rate_limit::check(&state.pool, peer.ip(), "refresh", &rate_key, 20, 60).await {
        Ok(true) => {}
        Ok(false) => return auth_failure(StatusCode::TOO_MANY_REQUESTS),
        Err(_) => {
            tracing::warn!("session refresh rate limit check failed");
            return auth_failure(StatusCode::SERVICE_UNAVAILABLE);
        }
    }
    match sessions::rotate_refresh_token(&state.pool, &request.refresh_token).await {
        Ok(Some(session)) => (
            StatusCode::OK,
            Json(SessionResponse {
                message: "Session refreshed.",
                session: Some(session),
            }),
        ),
        Ok(None) => auth_failure(StatusCode::UNAUTHORIZED),
        Err(_) => {
            tracing::warn!("session refresh failed");
            auth_failure(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}

async fn logout_session(
    State(state): State<AppState>,
    Json(request): Json<TokenRequest>,
) -> StatusCode {
    match sessions::logout(&state.pool, &request.refresh_token).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => {
            tracing::warn!("session logout failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

async fn request_password_reset(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<PasswordResetRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let (Some(pepper), Some(outbox_key), Some(rate_key)) =
        (state.otp_pepper, state.outbox_key, state.rate_limit_key)
    else {
        return service_unavailable();
    };
    match rate_limit::check(&state.pool, peer.ip(), "password_reset", &rate_key, 5, 600).await {
        Ok(true) => {}
        Ok(false) => return generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Err(_) => {
            tracing::warn!("password reset rate limit check failed");
            return service_unavailable();
        }
    }
    match verification::request_password_reset(&state.pool, &request.email, &pepper, &outbox_key)
        .await
    {
        Ok(_) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Err(_) => {
            tracing::warn!("password reset request failed");
            service_unavailable()
        }
    }
}

async fn confirm_password_reset(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<PasswordResetConfirmRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let (Some(pepper), Some(rate_key)) = (state.otp_pepper, state.rate_limit_key) else {
        return service_unavailable();
    };
    if crate::identity::validate_password(&request.new_password).is_err() {
        return generic_response(StatusCode::BAD_REQUEST, "Invalid password reset request.");
    }
    match rate_limit::check(&state.pool, peer.ip(), "password_reset", &rate_key, 5, 600).await {
        Ok(true) => {}
        Ok(false) => return generic_response(StatusCode::ACCEPTED, GENERIC_PASSWORD_RESET_MESSAGE),
        Err(_) => {
            tracing::warn!("password reset confirmation rate limit check failed");
            return service_unavailable();
        }
    }
    match verification::reset_password_with_code(
        &state.pool,
        &request.email,
        &request.code,
        request.new_password,
        &pepper,
    )
    .await
    {
        Ok(_) => generic_response(StatusCode::ACCEPTED, GENERIC_PASSWORD_RESET_MESSAGE),
        Err(_) => {
            tracing::warn!("password reset confirmation failed");
            service_unavailable()
        }
    }
}

async fn list_device_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<DeviceSessionsResponse>, StatusCode> {
    let token = bearer_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    match sessions::list_sessions(&state.pool, token).await {
        Ok(Some(sessions)) => Ok(Json(DeviceSessionsResponse { sessions })),
        Ok(None) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => {
            tracing::warn!("session list query failed");
            Err(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}

async fn revoke_device_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> StatusCode {
    let Some(token) = bearer_token(&headers) else {
        return StatusCode::UNAUTHORIZED;
    };
    match sessions::revoke_session(&state.pool, token, &session_id).await {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => {
            tracing::warn!("session revocation failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

async fn get_own_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ProfileResponse>, StatusCode> {
    let user_id = profile_actor(&state, &headers).await?;
    profile::get_own_profile(&state.pool, &user_id)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map(|profile| Json(ProfileResponse { profile }))
        .ok_or(StatusCode::NOT_FOUND)
}

async fn update_own_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<UpdateProfileRequest>,
) -> Result<Json<ProfileResponse>, StatusCode> {
    let user_id = profile_actor(&state, &headers).await?;
    if !profile::validate_profile(
        &request.display_name,
        &request.biography,
        &request.visibility,
    ) {
        return Err(StatusCode::BAD_REQUEST);
    }
    profile::update_own_profile(
        &state.pool,
        &user_id,
        &request.display_name,
        &request.biography,
        &request.visibility,
    )
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map(|profile| Json(ProfileResponse { profile }))
    .ok_or(StatusCode::NOT_FOUND)
}

async fn profile_actor(state: &AppState, headers: &HeaderMap) -> Result<String, StatusCode> {
    let token = bearer_token(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    sessions::authenticated_user_id(&state.pool, token)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .ok_or(StatusCode::UNAUTHORIZED)
}

async fn get_public_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<Json<profile::PublicProfile>, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    let username = identity::normalize_username(&username).map_err(|_| StatusCode::NOT_FOUND)?;
    profile::get_public_profile(&state.pool, &viewer, &username)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[derive(Deserialize)]
struct BlockPageQuery {
    after: Option<String>,
}

#[derive(Serialize)]
struct BlockPage {
    usernames: Vec<String>,
    next_after: Option<String>,
}

async fn list_blocks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<BlockPageQuery>,
) -> Result<Json<BlockPage>, StatusCode> {
    let owner = profile_actor(&state, &headers).await?;
    let after = query
        .after
        .map(|value| identity::normalize_username(&value))
        .transpose()
        .map_err(|_| StatusCode::BAD_REQUEST)?
        .unwrap_or_default();
    let mut usernames = profile::list_visible_blocks(&state.pool, &owner, &after)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let next_after = if usernames.len() > profile::BLOCK_PAGE_SIZE {
        usernames.truncate(profile::BLOCK_PAGE_SIZE);
        usernames.last().cloned()
    } else {
        None
    };
    Ok(Json(BlockPage {
        usernames,
        next_after,
    }))
}

async fn block_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    let username = identity::normalize_username(&username).map_err(|_| StatusCode::BAD_REQUEST)?;
    profile::block_profile(&state.pool, &viewer, &username)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unblock_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    let username = identity::normalize_username(&username).map_err(|_| StatusCode::BAD_REQUEST)?;
    profile::unblock_profile(&state.pool, &viewer, &username)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(StatusCode::NO_CONTENT)
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|value| !value.is_empty())
}

fn auth_failure(status: StatusCode) -> (StatusCode, Json<SessionResponse>) {
    (
        status,
        Json(SessionResponse {
            message: "Authentication credentials are invalid.",
            session: None,
        }),
    )
}

async fn verify_email(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<VerifyEmailRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };
    let Some(rate_key) = state.rate_limit_key else {
        return service_unavailable();
    };
    match rate_limit::check(&state.pool, peer.ip(), "verify_email", &rate_key, 20, 60).await {
        Ok(true) => {}
        Ok(false) => return too_many_requests(),
        Err(_) => {
            tracing::warn!("verification rate limit check failed");
            return service_unavailable();
        }
    }

    match verify_email_code(&state.pool, &request.email, &request.code, &pepper).await {
        Ok(_) => generic_response(StatusCode::ACCEPTED, GENERIC_VERIFICATION_MESSAGE),
        Err(_) => {
            tracing::warn!("email verification service failed");
            service_unavailable()
        }
    }
}

async fn resend_verification(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(request): Json<ResendVerificationRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };
    let Some(outbox_key) = state.outbox_key else {
        return service_unavailable();
    };
    let Some(rate_key) = state.rate_limit_key else {
        return service_unavailable();
    };
    match rate_limit::check(&state.pool, peer.ip(), "resend_email", &rate_key, 5, 60).await {
        Ok(true) => {}
        Ok(false) => return too_many_requests(),
        Err(_) => {
            tracing::warn!("verification resend rate limit check failed");
            return service_unavailable();
        }
    }

    match resend_pending_email_challenge(&state.pool, &request.email, &pepper, &outbox_key).await {
        Ok(true) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Ok(false) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Err(_) => {
            tracing::warn!("verification resend service failed");
            service_unavailable()
        }
    }
}

fn generic_response(status: StatusCode, message: &'static str) -> (StatusCode, Json<AuthResponse>) {
    (status, Json(AuthResponse { message }))
}

fn service_unavailable() -> (StatusCode, Json<AuthResponse>) {
    generic_response(
        StatusCode::SERVICE_UNAVAILABLE,
        "Identity service is temporarily unavailable.",
    )
}

fn too_many_requests() -> (StatusCode, Json<AuthResponse>) {
    generic_response(
        StatusCode::TOO_MANY_REQUESTS,
        "Please wait before trying again.",
    )
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request, http::StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_route_returns_ok() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://oi:oi@127.0.0.1:1/oi")
            .expect("a lazy pool does not connect until used");
        let response = super::application(pool)
            .oneshot(
                Request::builder()
                    .uri("/healthz")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .expect("health route responds");

        assert_eq!(response.status(), StatusCode::OK);
    }
}
