use std::sync::Arc;

use oi_api::{
    application, application_with_identity, database, email_delivery::SmtpVerificationSender,
};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL")?;
    let pool = database::connect_and_migrate(&database_url).await?;
    let configured_mailer = SmtpVerificationSender::from_env().map_err(std::io::Error::other)?;
    let configured_pepper = std::env::var("OI_OTP_PEPPER")
        .ok()
        .and_then(|encoded| oi_api::email_delivery::decode_pepper(&encoded));
    let configured_outbox_key = std::env::var("OI_OUTBOX_KEY")
        .ok()
        .and_then(|encoded| oi_api::email_outbox::decode_outbox_key(&encoded));
    let configured_rate_limit_key = std::env::var("OI_RATE_LIMIT_KEY")
        .ok()
        .and_then(|encoded| oi_api::rate_limit::decode_rate_limit_key(&encoded));
    let app = match (
        configured_mailer,
        configured_pepper,
        configured_outbox_key,
        configured_rate_limit_key,
    ) {
        (Some(mailer), Some(pepper), Some(key), Some(rate_key)) => {
            tokio::task::spawn_blocking(oi_api::sessions::warm_dummy_password_hash).await?;
            let mailer = Arc::new(mailer);
            tokio::spawn(oi_api::email_outbox::run(pool.clone(), mailer.clone(), key));
            application_with_identity(pool, Arc::from(pepper), Arc::from(key), Arc::from(rate_key))
        }
        (None, None, None, None) => application(pool),
        _ => return Err(std::io::Error::other("incomplete identity service configuration").into()),
    };
    let bind = std::env::var("OI_API_BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let listener = TcpListener::bind(bind).await?;
    tracing::info!("OI API listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
