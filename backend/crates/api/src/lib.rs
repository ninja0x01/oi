pub mod database;
pub mod email_delivery;
pub mod email_outbox;
pub mod identity;
pub mod rate_limit;
pub mod registration;
pub mod verification;

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, State},
    http::StatusCode,
    routing::{get, post},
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
        .route("/api/v1/auth/verify-email", post(verify_email))
        .route(
            "/api/v1/auth/verification/resend",
            post(resend_verification),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(state)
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

#[derive(Serialize)]
struct AuthResponse {
    message: &'static str,
}

const GENERIC_REGISTRATION_MESSAGE: &str =
    "If the details can be registered, an email with next steps will be sent.";
const GENERIC_VERIFICATION_MESSAGE: &str =
    "If the account and code are valid, email verification is complete.";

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
