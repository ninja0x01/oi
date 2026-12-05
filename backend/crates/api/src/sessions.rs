//! Opaque access and refresh token lifecycle with hashed database storage.

use rand::Rng;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::sync::OnceLock;

use crate::identity::{hash_password, normalize_email, verify_password};

const ACCESS_SECONDS: i64 = 15 * 60;
const REFRESH_DAYS: i64 = 30;
static DUMMY_PASSWORD_HASH: OnceLock<String> = OnceLock::new();

pub fn warm_dummy_password_hash() {
    let _ = dummy_password_hash();
}

fn dummy_password_hash() -> &'static str {
    DUMMY_PASSWORD_HASH
        .get_or_init(|| {
            hash_password("oi dummy password used only to balance login checks")
                .expect("fixed dummy password satisfies the hashing policy")
        })
        .as_str()
}

#[derive(Debug)]
pub enum SessionError {
    Database(sqlx::Error),
    PasswordWorker,
}

impl From<sqlx::Error> for SessionError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SessionCredentials {
    pub session_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_in: i64,
    pub refresh_expires_in: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct DeviceSession {
    pub session_id: String,
    #[schema(required = true)]
    pub device_label: Option<String>,
    pub created_at_epoch: i64,
    pub expires_at_epoch: i64,
    pub current: bool,
}

pub async fn login(
    pool: &PgPool,
    email: &str,
    password: String,
    device_label: Option<&str>,
) -> Result<Option<SessionCredentials>, SessionError> {
    let normalized = normalize_email(email).ok();
    let row = if let Some(email) = normalized {
        sqlx::query(
            "SELECT id::text AS user_id, password_hash, \
                    account_status = 'active' AND email_verified_at IS NOT NULL AS eligible \
             FROM app_users WHERE email_normalized = $1",
        )
        .bind(email)
        .fetch_optional(pool)
        .await?
    } else {
        None
    };
    let (user_id, password_hash, eligible) = match row {
        Some(row) => (
            Some(row.try_get::<String, _>("user_id")?),
            Some(row.try_get::<String, _>("password_hash")?),
            row.try_get::<bool, _>("eligible")?,
        ),
        None => (None, None, false),
    };
    let password_valid = tokio::task::spawn_blocking(move || {
        let password_hash = password_hash.unwrap_or_else(|| dummy_password_hash().to_owned());
        verify_password(&password, &password_hash)
    })
    .await
    .map_err(|_| SessionError::PasswordWorker)?;
    let Some(user_id) = user_id.filter(|_| eligible && password_valid) else {
        return Ok(None);
    };

    let mut transaction = pool.begin().await?;
    let credentials = create_session(&mut transaction, &user_id, device_label).await?;
    transaction.commit().await?;
    Ok(Some(credentials))
}

pub async fn rotate_refresh_token(
    pool: &PgPool,
    refresh_token: &str,
) -> Result<Option<SessionCredentials>, SessionError> {
    let token_digest = digest_token(refresh_token);
    let mut transaction = pool.begin().await?;
    let row = sqlx::query(
        "SELECT s.id::text AS session_id, s.user_id::text AS user_id, \
                s.device_label, s.revoked_at IS NOT NULL AS is_revoked, \
                s.expires_at > now() AS is_live, s.rotated_to_session_id IS NOT NULL AS was_rotated, \
                u.account_status = 'active' AS account_active \
         FROM auth_sessions s JOIN app_users u ON u.id = s.user_id \
         WHERE s.refresh_token_hash = $1 FOR UPDATE OF s",
    )
    .bind(token_digest.as_slice())
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(row) = row else {
        transaction.commit().await?;
        return Ok(None);
    };
    let session_id: String = row.try_get("session_id")?;
    let user_id: String = row.try_get("user_id")?;
    let device_label: Option<String> = row.try_get("device_label")?;
    let is_revoked: bool = row.try_get("is_revoked")?;
    let is_live: bool = row.try_get("is_live")?;
    let was_rotated: bool = row.try_get("was_rotated")?;
    let account_active: bool = row.try_get("account_active")?;

    if is_revoked && was_rotated {
        sqlx::query("UPDATE auth_sessions SET revoked_at = COALESCE(revoked_at, now()) WHERE user_id = $1::uuid")
            .bind(&user_id)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        return Ok(None);
    }
    if is_revoked || !is_live || !account_active {
        transaction.commit().await?;
        return Ok(None);
    }

    let credentials = create_session(&mut transaction, &user_id, device_label.as_deref()).await?;
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = now(), rotated_to_session_id = $2::uuid \
         WHERE id = $1::uuid",
    )
    .bind(session_id)
    .bind(&credentials.session_id)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Some(credentials))
}

pub async fn logout(pool: &PgPool, refresh_token: &str) -> Result<(), SessionError> {
    let token_digest = digest_token(refresh_token);
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = COALESCE(revoked_at, now()) \
         WHERE refresh_token_hash = $1",
    )
    .bind(token_digest.as_slice())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_sessions(
    pool: &PgPool,
    access_token: &str,
) -> Result<Option<Vec<DeviceSession>>, SessionError> {
    let access_digest = digest_token(access_token);
    let current = sqlx::query(
        "SELECT s.id::text AS session_id, s.user_id::text AS user_id \
         FROM auth_sessions s JOIN app_users u ON u.id = s.user_id \
         WHERE s.access_token_hash = $1 AND s.revoked_at IS NULL \
           AND s.access_expires_at > now() AND s.expires_at > now() \
           AND u.account_status = 'active'",
    )
    .bind(access_digest.as_slice())
    .fetch_optional(pool)
    .await?;
    let Some(current) = current else {
        return Ok(None);
    };
    let current_id: String = current.try_get("session_id")?;
    let user_id: String = current.try_get("user_id")?;
    let rows = sqlx::query(
        "SELECT id::text AS session_id, device_label, \
                extract(epoch FROM created_at)::bigint AS created_at_epoch, \
                extract(epoch FROM expires_at)::bigint AS expires_at_epoch \
         FROM auth_sessions WHERE user_id = $1::uuid AND revoked_at IS NULL AND expires_at > now() \
         ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let sessions = rows
        .into_iter()
        .map(|row| {
            let session_id: String = row.try_get("session_id")?;
            Ok(DeviceSession {
                current: session_id == current_id,
                session_id,
                device_label: row.try_get("device_label")?,
                created_at_epoch: row.try_get("created_at_epoch")?,
                expires_at_epoch: row.try_get("expires_at_epoch")?,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    Ok(Some(sessions))
}

pub async fn authenticated_user_id(
    pool: &PgPool,
    access_token: &str,
) -> Result<Option<String>, SessionError> {
    let access_digest = digest_token(access_token);
    sqlx::query_scalar(
        "SELECT s.user_id::text FROM auth_sessions s JOIN app_users u ON u.id = s.user_id \
         WHERE s.access_token_hash = $1 AND s.revoked_at IS NULL \
           AND s.access_expires_at > now() AND s.expires_at > now() \
           AND u.account_status = 'active'",
    )
    .bind(access_digest.as_slice())
    .fetch_optional(pool)
    .await
    .map_err(SessionError::Database)
}

pub async fn revoke_session(
    pool: &PgPool,
    access_token: &str,
    target_session_id: &str,
) -> Result<bool, SessionError> {
    let access_digest = digest_token(access_token);
    let mut transaction = pool.begin().await?;
    let user_id: Option<String> = sqlx::query_scalar(
        "SELECT s.user_id::text FROM auth_sessions s JOIN app_users u ON u.id = s.user_id \
         WHERE s.access_token_hash = $1 AND s.revoked_at IS NULL \
           AND s.access_expires_at > now() AND s.expires_at > now() \
           AND u.account_status = 'active' FOR UPDATE OF s",
    )
    .bind(access_digest.as_slice())
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(user_id) = user_id else {
        transaction.commit().await?;
        return Ok(false);
    };
    let result = sqlx::query(
        "UPDATE auth_sessions SET revoked_at = COALESCE(revoked_at, now()) \
         WHERE id = $1::uuid AND user_id = $2::uuid AND revoked_at IS NULL",
    )
    .bind(target_session_id)
    .bind(user_id)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(result.rows_affected() == 1)
}

async fn create_session(
    transaction: &mut Transaction<'_, Postgres>,
    user_id: &str,
    device_label: Option<&str>,
) -> Result<SessionCredentials, sqlx::Error> {
    let access_token = generate_token();
    let refresh_token = generate_token();
    let access_hash = digest_token(&access_token);
    let refresh_hash = digest_token(&refresh_token);
    let session_id: String = sqlx::query_scalar(
        "INSERT INTO auth_sessions \
         (user_id, refresh_token_hash, access_token_hash, access_expires_at, device_label, expires_at) \
         VALUES ($1::uuid, $2, $3, now() + ($4 * interval '1 second'), $5, \
                 now() + ($6 * interval '1 day')) RETURNING id::text",
    )
    .bind(user_id)
    .bind(refresh_hash.as_slice())
    .bind(access_hash.as_slice())
    .bind(ACCESS_SECONDS)
    .bind(device_label.map(|label| label.chars().take(120).collect::<String>()))
    .bind(REFRESH_DAYS)
    .fetch_one(&mut **transaction)
    .await?;

    Ok(SessionCredentials {
        session_id,
        access_token,
        refresh_token,
        access_expires_in: ACCESS_SECONDS,
        refresh_expires_in: REFRESH_DAYS * 24 * 60 * 60,
    })
}

fn generate_token() -> String {
    let mut bytes = [0_u8; 32];
    rand::rng().fill(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn digest_token(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::{digest_token, dummy_password_hash, generate_token};
    use crate::identity::verify_password;

    #[test]
    fn tokens_are_high_entropy_and_stored_as_one_way_digests() {
        let first = generate_token();
        let second = generate_token();
        assert_eq!(first.len(), 64);
        assert_ne!(first, second);
        assert_eq!(digest_token(&first).len(), 32);
        assert_ne!(digest_token(&first), first.as_bytes());
    }

    #[test]
    fn unknown_accounts_use_a_real_dummy_argon2_hash() {
        let hash = dummy_password_hash();
        assert!(hash.starts_with("$argon2id$"));
        assert!(!verify_password(
            "a separate sufficiently long passphrase",
            hash
        ));
    }
}
