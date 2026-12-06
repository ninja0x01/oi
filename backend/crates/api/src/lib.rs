mod comment_routes;
mod comments;
pub mod database;
pub mod email_delivery;
pub mod email_outbox;
pub mod identity;
mod mutes;
mod post_routes;
mod posts;
pub mod profile;
pub mod rate_limit;
pub mod registration;
mod relationship_routes;
mod relationships;
pub mod sessions;
pub mod verification;

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State},
    http::{
        HeaderMap, HeaderValue, Request, StatusCode,
        header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE},
    },
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::net::SocketAddr;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa_axum::{router::OpenApiRouter, routes};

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
    let (router, contract) = identity_router();
    let document = Bytes::from(contract.to_json().expect("OpenAPI metadata serializes"));

    router
        .route("/healthz", get(health))
        .route("/readyz", get(readiness))
        .route(
            "/openapi.json",
            get(move || async move { ([(CONTENT_TYPE, "application/json")], document) }),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn(no_store))
        .with_state(state)
}

pub fn identity_openapi() -> utoipa::openapi::OpenApi {
    identity_router().1
}

fn identity_router() -> (Router<AppState>, utoipa::openapi::OpenApi) {
    let (router, mut contract) = OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(login))
        .routes(routes!(refresh_session))
        .routes(routes!(logout_session))
        .routes(routes!(request_password_reset))
        .routes(routes!(confirm_password_reset))
        .routes(routes!(list_device_sessions))
        .routes(routes!(revoke_device_session))
        .routes(routes!(get_own_profile, update_own_profile))
        .routes(routes!(get_public_profile))
        .routes(routes!(list_blocks))
        .routes(routes!(block_profile, unblock_profile))
        .routes(routes!(verify_email))
        .routes(routes!(resend_verification))
        .merge(relationship_routes::router())
        .merge(post_routes::router())
        .merge(comment_routes::router())
        .split_for_parts();
    contract.info.title = "OI API".into();
    contract.info.description = Some(
        "The Rust API uses opaque bearer access tokens. JSON requests have a 16 KiB body limit. Responses use Cache-Control: no-store."
            .into(),
    );
    contract
        .components
        .get_or_insert_with(Default::default)
        .add_security_scheme(
            "access_token",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    (router, contract)
}

async fn no_store(request: Request<axum::body::Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[derive(Deserialize, utoipa::ToSchema)]
struct RegisterRequest {
    email: String,
    username: String,
    password: String,
    /// The registrant must confirm that they are at least 16 years old.
    confirms_age_16_plus: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct VerifyEmailRequest {
    email: String,
    code: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct ResendVerificationRequest {
    email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct LoginRequest {
    email: String,
    password: String,
    device_label: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct TokenRequest {
    refresh_token: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct PasswordResetRequest {
    email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct PasswordResetConfirmRequest {
    email: String,
    code: String,
    new_password: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct UpdateProfileRequest {
    #[schema(max_length = 60)]
    display_name: String,
    #[schema(max_length = 300)]
    biography: String,
    /// Either `private` or `public`.
    visibility: String,
}

#[derive(Serialize, utoipa::ToSchema)]
struct ProfileResponse {
    profile: profile::Profile,
}

#[derive(Serialize, utoipa::ToSchema)]
struct SessionResponse {
    message: &'static str,
    #[schema(required = true)]
    session: Option<sessions::SessionCredentials>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct DeviceSessionsResponse {
    sessions: Vec<sessions::DeviceSession>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct AuthResponse {
    message: &'static str,
}

const GENERIC_REGISTRATION_MESSAGE: &str =
    "If the details can be registered, an email with next steps will be sent.";
const GENERIC_VERIFICATION_MESSAGE: &str =
    "If the account and code are valid, email verification is complete.";
const GENERIC_PASSWORD_RESET_MESSAGE: &str =
    "If the account and code are eligible, the requested action is complete.";

#[utoipa::path(
    post, path = "/api/v1/auth/register",
    tag = "Authentication",
    summary = "Request registration",
    request_body = RegisterRequest,
    responses(
        (status = 202, description = "Generic acknowledgement; the underlying outcome is intentionally omitted", body = AuthResponse),
        (status = 400, description = "Invalid details or malformed JSON", content((AuthResponse = "application/json"), (String = "text/plain"))),
        (status = 429, description = "Rate limit reached", body = AuthResponse),
        (status = 503, description = "Service unavailable", body = AuthResponse),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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
        request.confirms_age_16_plus,
        &pepper,
        &outbox_key,
    )
    .await
    {
        Ok(_account) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
        Err(RegistrationError::Conflict) => {
            generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE)
        }
        Err(RegistrationError::InvalidInput(_) | RegistrationError::AgeConfirmationRequired) => {
            generic_response(StatusCode::BAD_REQUEST, "Invalid registration request.")
        }
        Err(_) => {
            tracing::error!("account registration failed");
            service_unavailable()
        }
    }
}

#[utoipa::path(
    post, path = "/api/v1/auth/login",
    tag = "Authentication",
    summary = "Sign in with email and password",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Request succeeded", body = SessionResponse),
        (status = 401, description = "Invalid authentication credentials", body = SessionResponse),
        (status = 429, description = "Rate limit reached", body = SessionResponse),
        (status = 503, description = "Service unavailable", body = SessionResponse),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/refresh",
    tag = "Authentication",
    summary = "Rotate session credentials",
    request_body = TokenRequest,
    responses(
        (status = 200, description = "Request succeeded", body = SessionResponse),
        (status = 401, description = "Invalid authentication credentials", body = SessionResponse),
        (status = 429, description = "Rate limit reached", body = SessionResponse),
        (status = 503, description = "Service unavailable", body = SessionResponse),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/logout",
    tag = "Authentication",
    summary = "Revoke a refresh session",
    request_body = TokenRequest,
    responses(
        (status = 204, description = "Request processed"),
        (status = 503, description = "Service unavailable"),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/password-reset",
    tag = "Authentication",
    summary = "Request an email password reset",
    request_body = PasswordResetRequest,
    responses(
        (status = 202, description = "Generic acknowledgement; the underlying outcome is intentionally omitted", body = AuthResponse),
        (status = 503, description = "Service unavailable", body = AuthResponse),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/password-reset/confirm",
    tag = "Authentication",
    summary = "Submit a reset code and replacement password",
    request_body = PasswordResetConfirmRequest,
    responses(
        (status = 202, description = "Generic acknowledgement; the underlying outcome is intentionally omitted", body = AuthResponse),
        (status = 400, description = "Invalid details or malformed JSON", content((AuthResponse = "application/json"), (String = "text/plain"))),
        (status = 503, description = "Service unavailable", body = AuthResponse),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    get, path = "/api/v1/auth/sessions",
    tag = "Devices",
    summary = "List the caller’s active sessions",
    security(("access_token" = [])),
    responses(
        (status = 200, description = "Request succeeded", body = DeviceSessionsResponse),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    delete, path = "/api/v1/auth/sessions/{session_id}",
    tag = "Devices",
    summary = "Revoke one of the caller’s sessions",
    security(("access_token" = [])),
    params(("session_id" = String, Path)),
    responses(
        (status = 204, description = "Request processed"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Resource unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    get, path = "/api/v1/me/profile",
    tag = "Profiles and privacy",
    summary = "Read the caller’s profile",
    security(("access_token" = [])),
    responses(
        (status = 200, description = "Request succeeded", body = ProfileResponse),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Resource unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    put, path = "/api/v1/me/profile",
    tag = "Profiles and privacy",
    summary = "Update the caller’s profile",
    request_body = UpdateProfileRequest,
    security(("access_token" = [])),
    responses(
        (status = 200, description = "Request succeeded", body = ProfileResponse),
        (status = 400, description = "Invalid fields (empty body) or malformed JSON", body = String, content_type = "text/plain"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Resource unavailable to the caller"),
        (status = 503, description = "Service unavailable"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    get, path = "/api/v1/profiles/{username}",
    tag = "Profiles and privacy",
    summary = "Look up a visible public profile",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 200, description = "Request succeeded", body = profile::PublicProfile),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Resource unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[derive(Serialize, utoipa::ToSchema)]
struct BlockPage {
    #[schema(max_items = 50)]
    usernames: Vec<String>,
    #[schema(required = true)]
    next_after: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/me/blocks",
    tag = "Profiles and privacy",
    summary = "List the caller’s visible blocked profiles",
    security(("access_token" = [])),
    params(("after" = Option<String>, Query, description = "Use the previous page’s next_after value")),
    responses(
        (status = 200, description = "Request succeeded", body = BlockPage),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    put, path = "/api/v1/me/blocks/{username}",
    tag = "Profiles and privacy",
    summary = "Block a profile by username",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Request processed"),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    delete, path = "/api/v1/me/blocks/{username}",
    tag = "Profiles and privacy",
    summary = "Unblock a profile by username",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Request processed"),
        (status = 400, description = "Invalid request"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/verify-email",
    tag = "Authentication",
    summary = "Submit an email verification code",
    request_body = VerifyEmailRequest,
    responses(
        (status = 202, description = "Generic acknowledgement; the underlying outcome is intentionally omitted", body = AuthResponse),
        (status = 429, description = "Rate limit reached", body = AuthResponse),
        (status = 503, description = "Service unavailable", body = AuthResponse),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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

#[utoipa::path(
    post, path = "/api/v1/auth/verification/resend",
    tag = "Authentication",
    summary = "Request another email verification code",
    request_body = ResendVerificationRequest,
    responses(
        (status = 202, description = "Generic acknowledgement; the underlying outcome is intentionally omitted", body = AuthResponse),
        (status = 429, description = "Rate limit reached", body = AuthResponse),
        (status = 503, description = "Service unavailable", body = AuthResponse),
        (status = 400, description = "Malformed JSON", body = String, content_type = "text/plain"),
        (status = 413, description = "JSON body exceeds 16 KiB", body = String, content_type = "text/plain"),
        (status = 415, description = "JSON content type required", body = String, content_type = "text/plain"),
        (status = 422, description = "JSON fields do not match the request schema", body = String, content_type = "text/plain")
    )
)]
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
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::{Value, json};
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

    #[tokio::test]
    async fn serves_openapi_contract_without_database_access() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://oi:oi@127.0.0.1:1/oi")
            .expect("a lazy pool does not connect until used");
        let response = super::application(pool)
            .oneshot(
                Request::builder()
                    .uri("/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let bytes = to_bytes(response.into_body(), 128 * 1024).await.unwrap();
        let contract: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            contract,
            serde_json::to_value(super::identity_openapi()).unwrap()
        );
        assert!(contract["openapi"].as_str().unwrap().starts_with("3.1."));
        let paths = contract["paths"].as_object().unwrap();
        assert_eq!(paths.len(), 27);
        assert_eq!(
            paths
                .values()
                .map(|path| path.as_object().unwrap().len())
                .sum::<usize>(),
            39
        );
        assert_eq!(
            contract["components"]["securitySchemes"]["access_token"]["scheme"],
            "bearer"
        );
        assert_eq!(
            paths["/api/v1/me/blocks"]["get"]["security"],
            json!([{ "access_token": [] }])
        );
        assert_eq!(
            paths["/api/v1/me/follow-requests/{username}"]["put"]["security"],
            json!([{ "access_token": [] }])
        );
        assert_eq!(
            paths["/api/v1/posts"]["post"]["security"],
            json!([{ "access_token": [] }])
        );
        assert_eq!(
            contract["components"]["schemas"]["CreatePostRequest"]["properties"]["body"]["maxLength"],
            super::posts::MAX_POST_BODY_CHARS
        );
        assert_eq!(
            contract["components"]["schemas"]["FollowRequestPage"]["properties"]["usernames"]["maxItems"],
            super::relationships::REQUEST_PAGE_SIZE
        );
        for (path, method) in [
            ("/api/v1/me/mutes", "get"),
            ("/api/v1/me/mutes/{username}", "put"),
            ("/api/v1/me/mutes/{username}", "delete"),
            ("/api/v1/posts/{post_id}/reactions", "get"),
            ("/api/v1/posts/{post_id}/reactions", "put"),
            ("/api/v1/posts/{post_id}/reactions", "delete"),
            ("/api/v1/posts/{post_id}/comments", "get"),
            ("/api/v1/posts/{post_id}/comments", "post"),
            ("/api/v1/posts/{post_id}/comments/{comment_id}", "patch"),
            ("/api/v1/posts/{post_id}/comments/{comment_id}", "delete"),
        ] {
            assert_eq!(
                paths[path][method]["security"],
                json!([{ "access_token": [] }])
            );
        }
        assert_eq!(
            contract["components"]["schemas"]["MutedAccountPage"]["properties"]["usernames"]["maxItems"],
            super::mutes::MUTE_PAGE_SIZE
        );
        assert!(paths["/api/v1/auth/login"]["post"]["security"].is_null());
        assert_eq!(
            paths["/api/v1/auth/login"]["post"]["requestBody"]["required"],
            true
        );
        assert_eq!(
            contract["components"]["schemas"]["BlockPage"]["properties"]["usernames"]["maxItems"],
            super::profile::BLOCK_PAGE_SIZE
        );
        let public_fields = contract["components"]["schemas"]["PublicProfile"]["properties"]
            .as_object()
            .unwrap();
        assert_eq!(
            public_fields
                .keys()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>(),
            [
                "biography",
                "display_name",
                "follow_accepted",
                "is_self",
                "username"
            ]
            .into_iter()
            .collect()
        );
    }
}
