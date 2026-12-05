//! Persistence and lifecycle handling for email verification challenges.
//!
//! Delivery is deliberately kept outside this module. Callers must send the
//! returned code through a configured mail adapter and must never log it.

use sqlx::{PgPool, Postgres, Transaction, postgres::PgRow};
use tokio::time::{Duration, Instant, sleep_until};

use crate::email_outbox::{OutboxError, enqueue_verification_in_transaction};
use crate::identity::{
    IdentityInputError, generate_otp, hash_password, normalize_email, otp_digest, verify_otp,
};

const CHALLENGE_LIFETIME_MINUTES: i64 = 10;

/// A newly persisted challenge and its transient delivery code.
///
/// The code is returned only to the trusted delivery layer; it is never stored
/// in plaintext in PostgreSQL.
pub struct NewEmailChallenge {
    pub id: String,
    pub code: String,
}

#[derive(Debug)]
pub enum VerificationError {
    Database(sqlx::Error),
    InvalidPepper(IdentityInputError),
    InvalidPassword(IdentityInputError),
    PasswordHashWorker,
    Outbox(OutboxError),
}

impl From<sqlx::Error> for VerificationError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl From<OutboxError> for VerificationError {
    fn from(error: OutboxError) -> Self {
        Self::Outbox(error)
    }
}

/// Creates a fresh email challenge, invalidating any prior active challenge.
pub async fn create_email_challenge(
    pool: &PgPool,
    user_id: &str,
    pepper: &[u8],
) -> Result<NewEmailChallenge, VerificationError> {
    let mut transaction = pool.begin().await?;
    let challenge =
        create_email_challenge_in_transaction(&mut transaction, user_id, pepper).await?;
    transaction.commit().await?;
    Ok(challenge)
}

/// Creates a verification resend for an unverified account with a per-account
/// cooldown and hourly cap. Unknown and ineligible addresses return `None`.
pub async fn resend_pending_email_challenge(
    pool: &PgPool,
    email: &str,
    pepper: &[u8],
    outbox_key: &[u8],
) -> Result<bool, VerificationError> {
    let Ok(email_normalized) = normalize_email(email) else {
        return Ok(false);
    };
    let mut transaction = pool.begin().await?;
    let user_id: Option<String> = sqlx::query_scalar(
        "SELECT id::text FROM app_users \
         WHERE email_normalized = $1 AND account_status = 'pending_contact' \
           AND email_verified_at IS NULL \
         FOR UPDATE",
    )
    .bind(email_normalized)
    .fetch_optional(&mut *transaction)
    .await?;

    let Some(user_id) = user_id else {
        transaction.commit().await?;
        return Ok(false);
    };

    let eligible: bool = sqlx::query_scalar(
        "SELECT count(*) < 3 AND COALESCE( \
             max(created_at) < now() - interval '30 seconds', true) \
         FROM verification_challenges \
         WHERE user_id = $1::uuid AND purpose = 'email_verify' \
           AND created_at > now() - interval '1 hour'",
    )
    .bind(&user_id)
    .fetch_one(&mut *transaction)
    .await?;

    if !eligible {
        transaction.commit().await?;
        return Ok(false);
    }

    let challenge =
        create_email_challenge_in_transaction(&mut transaction, &user_id, pepper).await?;
    enqueue_verification_in_transaction(
        &mut transaction,
        &challenge.id,
        &challenge.code,
        outbox_key,
    )
    .await
    .map_err(VerificationError::Outbox)?;
    transaction.commit().await?;
    Ok(true)
}

pub(crate) async fn create_email_challenge_in_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    user_id: &str,
    pepper: &[u8],
) -> Result<NewEmailChallenge, VerificationError> {
    create_challenge_in_transaction(transaction, user_id, pepper, "email_verify").await
}

async fn create_challenge_in_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    user_id: &str,
    pepper: &[u8],
    purpose: &'static str,
) -> Result<NewEmailChallenge, VerificationError> {
    let code = generate_otp();

    sqlx::query("SELECT id FROM app_users WHERE id = $1::uuid FOR UPDATE")
        .bind(user_id)
        .fetch_optional(&mut **transaction)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;

    // A replaced challenge must not remain deliverable with an unusable code.
    sqlx::query(
        "UPDATE verification_email_outbox o \
         SET dead_at = now(), claimed_at = NULL, encrypted_code = NULL, \
             last_failure_code = 'challenge_replaced' \
         FROM verification_challenges c \
         WHERE o.challenge_id = c.id AND c.user_id = $1::uuid \
           AND c.purpose = $2 AND c.consumed_at IS NULL \
           AND o.delivered_at IS NULL AND o.dead_at IS NULL",
    )
    .bind(user_id)
    .bind(purpose)
    .execute(&mut **transaction)
    .await?;

    sqlx::query(
        "UPDATE verification_challenges \
         SET consumed_at = now() \
         WHERE user_id = $1::uuid AND purpose = $2 AND consumed_at IS NULL",
    )
    .bind(user_id)
    .bind(purpose)
    .execute(&mut **transaction)
    .await?;

    // Insert a temporary fixed-size digest to obtain the challenge UUID, then
    // replace it with the account- and challenge-bound HMAC before commit.
    let id: String = sqlx::query_scalar(
        "INSERT INTO verification_challenges \
         (user_id, purpose, code_digest, expires_at) \
         VALUES ($1::uuid, $2, $3, now() + ($4 * interval '1 minute')) \
         RETURNING id::text",
    )
    .bind(user_id)
    .bind(purpose)
    .bind([0_u8; 32].as_slice())
    .bind(CHALLENGE_LIFETIME_MINUTES)
    .fetch_one(&mut **transaction)
    .await?;

    let digest =
        otp_digest(pepper, user_id, &id, &code).map_err(VerificationError::InvalidPepper)?;
    sqlx::query("UPDATE verification_challenges SET code_digest = $1 WHERE id = $2::uuid")
        .bind(digest.as_slice())
        .bind(&id)
        .execute(&mut **transaction)
        .await?;

    Ok(NewEmailChallenge { id, code })
}

/// Verifies an email code, consuming it once and activating pending accounts.
/// Invalid, expired, exhausted, consumed, and unknown challenges all return
/// `Ok(false)` so an HTTP layer can use one generic external response.
pub async fn verify_email_challenge(
    pool: &PgPool,
    user_id: &str,
    challenge_id: &str,
    candidate_code: &str,
    pepper: &[u8],
) -> Result<bool, VerificationError> {
    let mut transaction = pool.begin().await?;
    let row = sqlx::query(
        "SELECT code_digest, expires_at > now() AS is_live, attempts, max_attempts \
         FROM verification_challenges \
         WHERE id = $1::uuid AND user_id = $2::uuid \
           AND purpose = 'email_verify' AND consumed_at IS NULL \
         FOR UPDATE",
    )
    .bind(challenge_id)
    .bind(user_id)
    .fetch_optional(&mut *transaction)
    .await?;

    let result = verify_loaded_challenge(
        &mut transaction,
        row,
        user_id,
        challenge_id,
        candidate_code,
        pepper,
        "email_verify",
    )
    .await?;
    transaction.commit().await?;
    Ok(result)
}

/// Finds the latest active email challenge by normalized address and verifies
/// it without exposing whether an account or challenge exists.
pub async fn verify_email_code(
    pool: &PgPool,
    email: &str,
    candidate_code: &str,
    pepper: &[u8],
) -> Result<bool, VerificationError> {
    let Ok(email_normalized) = normalize_email(email) else {
        return Ok(false);
    };
    let mut transaction = pool.begin().await?;
    let row = sqlx::query(
        "SELECT u.id::text AS user_id, c.id::text AS challenge_id, \
                c.code_digest, c.expires_at > now() AS is_live, c.attempts, c.max_attempts \
         FROM app_users u \
         JOIN verification_challenges c ON c.user_id = u.id \
         WHERE u.email_normalized = $1 AND c.purpose = 'email_verify' \
           AND c.consumed_at IS NULL \
         ORDER BY c.created_at DESC LIMIT 1 FOR UPDATE OF c",
    )
    .bind(email_normalized)
    .fetch_optional(&mut *transaction)
    .await?;

    let Some(row) = row else {
        transaction.commit().await?;
        return Ok(false);
    };
    let user_id: String = sqlx::Row::try_get(&row, "user_id")?;
    let challenge_id: String = sqlx::Row::try_get(&row, "challenge_id")?;
    let result = verify_loaded_challenge(
        &mut transaction,
        Some(row),
        &user_id,
        &challenge_id,
        candidate_code,
        pepper,
        "email_verify",
    )
    .await?;
    transaction.commit().await?;
    Ok(result)
}

async fn verify_loaded_challenge(
    transaction: &mut Transaction<'_, Postgres>,
    row: Option<PgRow>,
    user_id: &str,
    challenge_id: &str,
    candidate_code: &str,
    pepper: &[u8],
    purpose: &'static str,
) -> Result<bool, VerificationError> {
    let Some(row) = row else {
        return Ok(false);
    };

    let digest: Vec<u8> = sqlx::Row::try_get(&row, "code_digest")?;
    let is_live: bool = sqlx::Row::try_get(&row, "is_live")?;
    let attempts: i16 = sqlx::Row::try_get(&row, "attempts")?;
    let max_attempts: i16 = sqlx::Row::try_get(&row, "max_attempts")?;

    if !is_live || attempts >= max_attempts {
        sqlx::query(
            "UPDATE verification_challenges SET consumed_at = now() \
             WHERE id = $1::uuid AND consumed_at IS NULL",
        )
        .bind(challenge_id)
        .execute(&mut **transaction)
        .await?;
        return Ok(false);
    }

    if !verify_otp(pepper, user_id, challenge_id, candidate_code, &digest) {
        sqlx::query(
            "UPDATE verification_challenges \
             SET attempts = attempts + 1, \
                 consumed_at = CASE WHEN attempts + 1 >= max_attempts THEN now() ELSE consumed_at END \
             WHERE id = $1::uuid AND consumed_at IS NULL",
        )
        .bind(challenge_id)
        .execute(&mut **transaction)
        .await?;
        return Ok(false);
    }

    sqlx::query(
        "UPDATE verification_challenges SET consumed_at = now() \
         WHERE id = $1::uuid AND consumed_at IS NULL",
    )
    .bind(challenge_id)
    .execute(&mut **transaction)
    .await?;
    if purpose == "email_verify" {
        sqlx::query(
            "UPDATE app_users \
             SET email_verified_at = COALESCE(email_verified_at, now()), \
                 account_status = CASE WHEN account_status = 'pending_contact' THEN 'active' ELSE account_status END, \
                 updated_at = now() \
             WHERE id = $1::uuid AND account_status IN ('pending_contact', 'active', 'suspended')",
        )
        .bind(user_id)
        .execute(&mut **transaction)
        .await?;
    }

    Ok(true)
}

/// Enqueues a time-limited reset code for an active, verified account. `false`
/// covers unknown, ineligible, and throttled addresses for a generic HTTP path.
pub async fn request_password_reset(
    pool: &PgPool,
    email: &str,
    pepper: &[u8],
    outbox_key: &[u8],
) -> Result<bool, VerificationError> {
    let minimum_response_time = Instant::now() + Duration::from_millis(75);
    let result = request_password_reset_inner(pool, email, pepper, outbox_key).await;
    sleep_until(minimum_response_time).await;
    result
}

async fn request_password_reset_inner(
    pool: &PgPool,
    email: &str,
    pepper: &[u8],
    outbox_key: &[u8],
) -> Result<bool, VerificationError> {
    let Ok(email_normalized) = normalize_email(email) else {
        return Ok(false);
    };
    let mut transaction = pool.begin().await?;
    let user_id: Option<String> = sqlx::query_scalar(
        "SELECT id::text FROM app_users \
         WHERE email_normalized = $1 AND account_status = 'active' AND email_verified_at IS NOT NULL \
         FOR UPDATE",
    )
    .bind(email_normalized)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(user_id) = user_id else {
        transaction.commit().await?;
        return Ok(false);
    };
    let eligible: bool = sqlx::query_scalar(
        "SELECT count(*) < 3 AND COALESCE(max(created_at) < now() - interval '30 seconds', true) \
         FROM verification_challenges WHERE user_id = $1::uuid AND purpose = 'password_reset' \
           AND created_at > now() - interval '1 hour'",
    )
    .bind(&user_id)
    .fetch_one(&mut *transaction)
    .await?;
    if !eligible {
        transaction.commit().await?;
        return Ok(false);
    }
    let challenge =
        create_challenge_in_transaction(&mut transaction, &user_id, pepper, "password_reset")
            .await?;
    enqueue_verification_in_transaction(
        &mut transaction,
        &challenge.id,
        &challenge.code,
        outbox_key,
    )
    .await?;
    transaction.commit().await?;
    Ok(true)
}

/// Consumes a reset code and atomically updates the password and revokes all
/// active sessions. Unknown and invalid codes share the same `false` result.
pub async fn reset_password_with_code(
    pool: &PgPool,
    email: &str,
    code: &str,
    new_password: String,
    pepper: &[u8],
) -> Result<bool, VerificationError> {
    let password_hash = tokio::task::spawn_blocking(move || hash_password(&new_password))
        .await
        .map_err(|_| VerificationError::PasswordHashWorker)?
        .map_err(VerificationError::InvalidPassword)?;
    let Ok(email_normalized) = normalize_email(email) else {
        return Ok(false);
    };
    let mut transaction = pool.begin().await?;
    let row = sqlx::query(
        "SELECT u.id::text AS user_id, c.id::text AS challenge_id, \
                c.code_digest, c.expires_at > now() AS is_live, c.attempts, c.max_attempts \
         FROM app_users u JOIN verification_challenges c ON c.user_id = u.id \
         WHERE u.email_normalized = $1 AND u.account_status = 'active' \
           AND u.email_verified_at IS NOT NULL AND c.purpose = 'password_reset' \
           AND c.consumed_at IS NULL ORDER BY c.created_at DESC LIMIT 1 \
         FOR UPDATE OF u, c",
    )
    .bind(email_normalized)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(row) = row else {
        transaction.commit().await?;
        return Ok(false);
    };
    let user_id: String = sqlx::Row::try_get(&row, "user_id")?;
    let challenge_id: String = sqlx::Row::try_get(&row, "challenge_id")?;
    let valid = verify_loaded_challenge(
        &mut transaction,
        Some(row),
        &user_id,
        &challenge_id,
        code,
        pepper,
        "password_reset",
    )
    .await?;
    if valid {
        sqlx::query(
            "UPDATE app_users SET password_hash = $1, updated_at = now() WHERE id = $2::uuid",
        )
        .bind(password_hash)
        .bind(&user_id)
        .execute(&mut *transaction)
        .await?;
        sqlx::query("UPDATE auth_sessions SET revoked_at = COALESCE(revoked_at, now()) WHERE user_id = $1::uuid")
            .bind(&user_id)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(valid)
}
