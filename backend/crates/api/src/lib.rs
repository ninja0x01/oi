pub mod database;
pub mod email_delivery;
pub mod identity;
pub mod registration;
pub mod verification;

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    email_delivery::VerificationEmailSender,
    registration::{RegistrationError, create_pending_account},
    verification::{resend_pending_email_challenge, verify_email_code},
};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    mailer: Option<Arc<dyn VerificationEmailSender>>,
    otp_pepper: Option<Arc<[u8]>>,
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
        mailer: None,
        otp_pepper: None,
    })
}

pub fn application_with_identity(
    pool: PgPool,
    mailer: Arc<dyn VerificationEmailSender>,
    otp_pepper: Arc<[u8]>,
) -> Router {
    application_with_state(AppState {
        pool,
        mailer: Some(mailer),
        otp_pepper: Some(otp_pepper),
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
    Json(request): Json<RegisterRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(mailer) = state.mailer else {
        return service_unavailable();
    };
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };

    match create_pending_account(
        &state.pool,
        &request.email,
        &request.username,
        request.password,
        &pepper,
    )
    .await
    {
        Ok(account) => {
            if mailer
                .send_verification(&account.email_normalized, &account.email_challenge.code)
                .await
                .is_err()
            {
                tracing::warn!("verification email delivery failed");
            }
            generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE)
        }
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
    Json(request): Json<VerifyEmailRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };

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
    Json(request): Json<ResendVerificationRequest>,
) -> (StatusCode, Json<AuthResponse>) {
    let Some(mailer) = state.mailer else {
        return service_unavailable();
    };
    let Some(pepper) = state.otp_pepper else {
        return service_unavailable();
    };

    match resend_pending_email_challenge(&state.pool, &request.email, &pepper).await {
        Ok(Some(challenge)) => {
            let Ok(normalized_email) = crate::identity::normalize_email(&request.email) else {
                return generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE);
            };
            if mailer
                .send_verification(&normalized_email, &challenge.code)
                .await
                .is_err()
            {
                tracing::warn!("verification email delivery failed");
            }
            generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE)
        }
        Ok(None) => generic_response(StatusCode::ACCEPTED, GENERIC_REGISTRATION_MESSAGE),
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
