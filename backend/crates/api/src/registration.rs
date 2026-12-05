//! Transactional creation of pending accounts and their verification challenge.
//!
//! This service does not expose an HTTP endpoint or deliver mail. Its returned
//! code must be passed directly to a configured delivery adapter, never logged
//! or included in an API response.

use sqlx::PgPool;

use crate::{
    email_outbox::{OutboxError, enqueue_verification_in_transaction},
    identity::{IdentityInputError, hash_password, normalize_email, normalize_username},
    verification::{VerificationError, create_email_challenge_in_transaction},
};

pub struct PendingAccount {
    pub user_id: String,
    pub email_normalized: String,
    pub username_normalized: String,
}

#[derive(Debug)]
pub enum RegistrationError {
    InvalidInput(IdentityInputError),
    AgeConfirmationRequired,
    Conflict,
    Database(sqlx::Error),
    PasswordHashWorker,
    VerificationPepper(IdentityInputError),
    Outbox(OutboxError),
}

impl From<sqlx::Error> for RegistrationError {
    fn from(error: sqlx::Error) -> Self {
        if is_unique_violation(&error) {
            Self::Conflict
        } else {
            Self::Database(error)
        }
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(database_error) if database_error.code().as_deref() == Some("23505"))
}

/// Creates a pending account, private profile, and initial email challenge in
/// one transaction. Unique email/username conflicts share one error variant so
/// HTTP handlers can return the same generic response for either condition.
pub async fn create_pending_account(
    pool: &PgPool,
    email: &str,
    username: &str,
    password: String,
    confirms_age_16_plus: bool,
    otp_pepper: &[u8],
    outbox_key: &[u8],
) -> Result<PendingAccount, RegistrationError> {
    if !confirms_age_16_plus {
        return Err(RegistrationError::AgeConfirmationRequired);
    }
    let email_normalized = normalize_email(email).map_err(RegistrationError::InvalidInput)?;
    let username_normalized =
        normalize_username(username).map_err(RegistrationError::InvalidInput)?;

    let password_hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| RegistrationError::PasswordHashWorker)?
        .map_err(RegistrationError::InvalidInput)?;

    let mut transaction = pool.begin().await.map_err(RegistrationError::from)?;
    let inserted_user = sqlx::query_scalar::<_, String>(
        "INSERT INTO app_users (email_normalized, password_hash, age_16_plus_confirmed_at) \
         VALUES ($1, $2, now()) RETURNING id::text",
    )
    .bind(&email_normalized)
    .bind(password_hash)
    .fetch_one(&mut *transaction)
    .await
    .map_err(RegistrationError::from)?;

    sqlx::query("INSERT INTO profiles (user_id, username_normalized) VALUES ($1::uuid, $2)")
        .bind(&inserted_user)
        .bind(&username_normalized)
        .execute(&mut *transaction)
        .await
        .map_err(RegistrationError::from)?;

    let email_challenge =
        create_email_challenge_in_transaction(&mut transaction, &inserted_user, otp_pepper)
            .await
            .map_err(|error| match error {
                VerificationError::Database(error) => RegistrationError::from(error),
                VerificationError::InvalidPepper(error) => {
                    RegistrationError::VerificationPepper(error)
                }
                VerificationError::Outbox(error) => RegistrationError::Outbox(error),
                VerificationError::InvalidPassword(error) => RegistrationError::InvalidInput(error),
                VerificationError::PasswordHashWorker => RegistrationError::PasswordHashWorker,
            })?;
    enqueue_verification_in_transaction(
        &mut transaction,
        &email_challenge.id,
        &email_challenge.code,
        outbox_key,
    )
    .await
    .map_err(RegistrationError::Outbox)?;

    transaction
        .commit()
        .await
        .map_err(RegistrationError::from)?;

    Ok(PendingAccount {
        user_id: inserted_user,
        email_normalized,
        username_normalized,
    })
}
