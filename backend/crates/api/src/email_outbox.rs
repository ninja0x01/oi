//! Encrypted transactional outbox for verification email delivery.

use std::time::Duration;

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use rand::Rng;
use sqlx::{PgPool, Postgres, Row, Transaction};
use tokio::time::sleep;

use crate::email_delivery::VerificationEmailSender;

const MAX_DELIVERY_ATTEMPTS: i16 = 8;

#[derive(Debug)]
pub enum OutboxError {
    Database(sqlx::Error),
    InvalidKey,
    Encryption,
}

impl From<sqlx::Error> for OutboxError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

/// Parses an exactly 32-byte hex key. Keys belong in a secret manager or an
/// untracked local environment file, never in source control.
pub fn decode_outbox_key(encoded: &str) -> Option<[u8; 32]> {
    if encoded.len() != 64 || !encoded.is_ascii() {
        return None;
    }
    let mut decoded = [0_u8; 32];
    let (pairs, remainder) = encoded.as_bytes().as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    for (index, pair) in pairs.iter().enumerate() {
        let high = (pair[0] as char).to_digit(16)? as u8;
        let low = (pair[1] as char).to_digit(16)? as u8;
        decoded[index] = (high << 4) | low;
    }
    Some(decoded)
}

pub async fn enqueue_verification_in_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    challenge_id: &str,
    code: &str,
    key: &[u8],
) -> Result<(), OutboxError> {
    let (nonce, ciphertext) = encrypt_code(challenge_id, code, key)?;
    sqlx::query(
        "INSERT INTO verification_email_outbox (challenge_id, nonce, encrypted_code) \
         VALUES ($1::uuid, $2, $3)",
    )
    .bind(challenge_id)
    .bind(nonce.as_slice())
    .bind(ciphertext)
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

fn encrypt_code(
    challenge_id: &str,
    code: &str,
    key: &[u8],
) -> Result<([u8; 24], Vec<u8>), OutboxError> {
    if key.len() != 32 || code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(OutboxError::InvalidKey);
    }
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| OutboxError::InvalidKey)?;
    let mut nonce = [0_u8; 24];
    rand::rng().fill(&mut nonce);
    let aad = format!("oi-verification-email-v1:{challenge_id}");
    let nonce = XNonce::from(nonce);
    let ciphertext = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: code.as_bytes(),
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| OutboxError::Encryption)?;
    Ok((nonce.into(), ciphertext))
}

fn decrypt_code(
    challenge_id: &str,
    nonce: &[u8],
    ciphertext: &[u8],
    key: &[u8],
) -> Result<String, OutboxError> {
    if key.len() != 32 || nonce.len() != 24 {
        return Err(OutboxError::InvalidKey);
    }
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| OutboxError::InvalidKey)?;
    let aad = format!("oi-verification-email-v1:{challenge_id}");
    let nonce_array: [u8; 24] = nonce.try_into().map_err(|_| OutboxError::InvalidKey)?;
    let nonce = XNonce::from(nonce_array);
    let plaintext = cipher
        .decrypt(
            &nonce,
            Payload {
                msg: ciphertext,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| OutboxError::Encryption)?;
    String::from_utf8(plaintext).map_err(|_| OutboxError::Encryption)
}

/// Delivers one queued email. It returns `false` when no row was due. Claimed
/// rows are retried after a five-minute lease if a worker exits unexpectedly.
pub async fn process_one(
    pool: &PgPool,
    sender: &dyn VerificationEmailSender,
    key: &[u8],
) -> Result<bool, OutboxError> {
    let mut transaction = pool.begin().await?;
    let row = sqlx::query(
        "SELECT o.challenge_id::text AS challenge_id, u.email_normalized, \
                o.nonce, o.encrypted_code, o.attempts \
         FROM verification_email_outbox o \
         JOIN verification_challenges c ON c.id = o.challenge_id \
         JOIN app_users u ON u.id = c.user_id \
         WHERE o.delivered_at IS NULL AND o.dead_at IS NULL \
           AND o.encrypted_code IS NOT NULL AND o.available_at <= now() \
           AND (o.claimed_at IS NULL OR o.claimed_at < now() - interval '5 minutes') \
         ORDER BY o.created_at \
         FOR UPDATE OF o SKIP LOCKED LIMIT 1",
    )
    .fetch_optional(&mut *transaction)
    .await?;

    let Some(row) = row else {
        transaction.commit().await?;
        return Ok(false);
    };

    let challenge_id: String = row.try_get("challenge_id")?;
    let email: String = row.try_get("email_normalized")?;
    let nonce: Vec<u8> = row.try_get("nonce")?;
    let ciphertext: Vec<u8> = row.try_get("encrypted_code")?;
    let attempts: i16 = row.try_get("attempts")?;
    sqlx::query(
        "UPDATE verification_email_outbox SET claimed_at = now() WHERE challenge_id = $1::uuid",
    )
    .bind(&challenge_id)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;

    let code = match decrypt_code(&challenge_id, &nonce, &ciphertext, key) {
        Ok(code) => code,
        Err(_) => {
            sqlx::query(
                "UPDATE verification_email_outbox \
                 SET dead_at = now(), claimed_at = NULL, encrypted_code = NULL, \
                     last_failure_code = 'decrypt_failed' \
                 WHERE challenge_id = $1::uuid AND delivered_at IS NULL",
            )
            .bind(&challenge_id)
            .execute(pool)
            .await?;
            return Ok(true);
        }
    };

    if sender.send_verification(&email, &code).await.is_ok() {
        sqlx::query(
            "UPDATE verification_email_outbox \
             SET delivered_at = now(), claimed_at = NULL, encrypted_code = NULL, \
                 last_failure_code = NULL \
             WHERE challenge_id = $1::uuid AND delivered_at IS NULL",
        )
        .bind(&challenge_id)
        .execute(pool)
        .await?;
        return Ok(true);
    }

    let next_attempt = attempts.saturating_add(1);
    let retry_seconds = 10_i32.saturating_mul(2_i32.saturating_pow(attempts.max(0) as u32));
    sqlx::query(
        "UPDATE verification_email_outbox \
         SET attempts = attempts + 1, claimed_at = NULL, \
             available_at = now() + make_interval(secs => $2::double precision), \
             dead_at = CASE WHEN attempts + 1 >= $3 THEN now() ELSE dead_at END, \
             encrypted_code = CASE WHEN attempts + 1 >= $3 THEN NULL ELSE encrypted_code END, \
             last_failure_code = 'smtp_failed' \
         WHERE challenge_id = $1::uuid AND delivered_at IS NULL",
    )
    .bind(&challenge_id)
    .bind(retry_seconds)
    .bind(MAX_DELIVERY_ATTEMPTS)
    .execute(pool)
    .await?;
    if next_attempt >= MAX_DELIVERY_ATTEMPTS {
        tracing::error!("verification email delivery exhausted retries");
    }
    Ok(true)
}

pub async fn run(pool: PgPool, sender: std::sync::Arc<dyn VerificationEmailSender>, key: [u8; 32]) {
    loop {
        match process_one(&pool, sender.as_ref(), &key).await {
            Ok(true) => continue,
            Ok(false) => sleep(Duration::from_secs(1)).await,
            Err(_) => {
                tracing::error!("verification email outbox processing failed");
                sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_outbox_key, decrypt_code, encrypt_code};

    #[test]
    fn outbox_key_is_exactly_32_bytes_of_hex() {
        assert_eq!(decode_outbox_key(&"ab".repeat(32)), Some([0xab; 32]));
        assert!(decode_outbox_key(&"ab".repeat(31)).is_none());
        assert!(decode_outbox_key(&format!("{}xz", "ab".repeat(31))).is_none());
    }

    #[test]
    fn verification_codes_are_encrypted_and_context_bound() {
        let key = [23_u8; 32];
        let (nonce, ciphertext) = encrypt_code("challenge-1", "004201", &key).unwrap();
        assert_ne!(ciphertext.as_slice(), b"004201");
        assert_eq!(
            decrypt_code("challenge-1", &nonce, &ciphertext, &key).unwrap(),
            "004201"
        );
        assert!(decrypt_code("challenge-2", &nonce, &ciphertext, &key).is_err());
        assert!(decrypt_code("challenge-1", &nonce, &ciphertext, &[24_u8; 32]).is_err());
    }
}
