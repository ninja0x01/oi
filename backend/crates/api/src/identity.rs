//! Identity input handling and credential primitives.
//!
//! Persistence, delivery, expiry, attempt limits, and abuse controls belong to
//! the identity service layer. These helpers deliberately do not log secrets.

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use hmac::{Hmac, Mac};
use rand::Rng;
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

const MIN_PASSWORD_CHARS: usize = 12;
const MAX_PASSWORD_CHARS: usize = 128;
const MAX_EMAIL_BYTES: usize = 254;
const MIN_OTP_PEPPER_BYTES: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentityInputError {
    InvalidEmail,
    InvalidUsername,
    InvalidPassword,
    InvalidOtp,
    WeakOtpPepper,
    HashingFailed,
}

/// Trims and ASCII-case-folds a basic email address for account lookup.
/// Internationalized email addresses are intentionally rejected until IDNA/EAI
/// handling and provider behavior are specified.
pub fn normalize_email(input: &str) -> Result<String, IdentityInputError> {
    let trimmed = input.trim();
    if trimmed.is_empty() || !trimmed.is_ascii() || trimmed.len() > MAX_EMAIL_BYTES {
        return Err(IdentityInputError::InvalidEmail);
    }

    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(IdentityInputError::InvalidEmail);
    };
    if local.is_empty()
        || local.len() > 64
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
        || trimmed.matches('@').count() != 1
        || trimmed
            .bytes()
            .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
    {
        return Err(IdentityInputError::InvalidEmail);
    }

    Ok(trimmed.to_ascii_lowercase())
}

/// Returns the canonical username used for uniqueness and account lookup.
pub fn normalize_username(input: &str) -> Result<String, IdentityInputError> {
    let username = input.trim().to_ascii_lowercase();
    let valid_length = (3..=30).contains(&username.len());
    let valid_characters = username.bytes().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'.'
    });
    let valid_edges = !username.starts_with('.') && !username.ends_with('.');
    let no_repeated_dots = !username.contains("..");

    if valid_length && valid_characters && valid_edges && no_repeated_dots {
        Ok(username)
    } else {
        Err(IdentityInputError::InvalidUsername)
    }
}

/// Enforces the initial password length bounds before expensive hashing.
/// Password composition rules are avoided so passphrases and password managers work.
pub fn validate_password(password: &str) -> Result<(), IdentityInputError> {
    let characters = password.chars().count();
    if !(MIN_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&characters) {
        return Err(IdentityInputError::InvalidPassword);
    }
    Ok(())
}

/// Hashes a password using Argon2id with the library's PHC-encoded defaults.
/// Tune parameters against deployment hardware before production use.
pub fn hash_password(password: &str) -> Result<String, IdentityInputError> {
    validate_password(password)?;
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| IdentityInputError::HashingFailed)
}

/// Verifies a password against a PHC-encoded Argon2 hash.
pub fn verify_password(password: &str, encoded_hash: &str) -> bool {
    if validate_password(password).is_err() {
        return false;
    }
    let Ok(parsed_hash) = PasswordHash::new(encoded_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

/// Generates a six-digit, zero-padded verification code using the OS-backed RNG.
/// The caller must enforce challenge expiry, one-time use, and attempt limits.
pub fn generate_otp() -> String {
    let code = rand::rng().random_range(0_u32..1_000_000);
    format!("{code:06}")
}

/// Computes a keyed digest suitable for storing an OTP challenge instead of the
/// code itself. The caller must use a dedicated, secret pepper of at least 32 bytes.
pub fn otp_digest(
    pepper: &[u8],
    account_key: &str,
    challenge_id: &str,
    code: &str,
) -> Result<[u8; 32], IdentityInputError> {
    if pepper.len() < MIN_OTP_PEPPER_BYTES {
        return Err(IdentityInputError::WeakOtpPepper);
    }
    if account_key.is_empty()
        || challenge_id.is_empty()
        || code.len() != 6
        || !code.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(IdentityInputError::InvalidOtp);
    }

    let mut mac =
        HmacSha256::new_from_slice(pepper).map_err(|_| IdentityInputError::WeakOtpPepper)?;
    mac.update(b"oi-email-otp-v1\0");
    for field in [
        account_key.as_bytes(),
        challenge_id.as_bytes(),
        code.as_bytes(),
    ] {
        mac.update(&(field.len() as u64).to_be_bytes());
        mac.update(field);
    }
    let output = mac.finalize().into_bytes();
    let mut digest = [0_u8; 32];
    digest.copy_from_slice(&output);
    Ok(digest)
}

/// Verifies a candidate code without an early exit on digest content.
pub fn verify_otp(
    pepper: &[u8],
    account_key: &str,
    challenge_id: &str,
    code: &str,
    expected_digest: &[u8],
) -> bool {
    let Ok(actual_digest) = otp_digest(pepper, account_key, challenge_id, code) else {
        return false;
    };
    actual_digest.len() == expected_digest.len() && bool::from(actual_digest.ct_eq(expected_digest))
}

#[cfg(test)]
mod tests {
    use super::{
        IdentityInputError, generate_otp, hash_password, normalize_email, normalize_username,
        otp_digest, validate_password, verify_otp, verify_password,
    };

    #[test]
    fn email_is_trimmed_and_case_normalized() {
        assert_eq!(
            normalize_email("  OI.User@Example.COM "),
            Ok("oi.user@example.com".into())
        );
        assert_eq!(
            normalize_email("not-an-email"),
            Err(IdentityInputError::InvalidEmail)
        );
        assert_eq!(
            normalize_email("person@example.com@other.com"),
            Err(IdentityInputError::InvalidEmail)
        );
        assert_eq!(
            normalize_email("person@localhost"),
            Err(IdentityInputError::InvalidEmail)
        );
    }

    #[test]
    fn username_is_normalized_and_constrained() {
        assert_eq!(
            normalize_username("  Oi.Creator_7 "),
            Ok("oi.creator_7".into())
        );
        assert_eq!(
            normalize_username("ab"),
            Err(IdentityInputError::InvalidUsername)
        );
        assert_eq!(
            normalize_username(".leading"),
            Err(IdentityInputError::InvalidUsername)
        );
        assert_eq!(
            normalize_username("double..dot"),
            Err(IdentityInputError::InvalidUsername)
        );
        assert_eq!(
            normalize_username("has space"),
            Err(IdentityInputError::InvalidUsername)
        );
    }

    #[test]
    fn password_hash_is_salted_and_verifiable() {
        let password = "a long passphrase with spaces";
        let first_hash = hash_password(password).expect("valid password hashes");
        let second_hash = hash_password(password).expect("valid password hashes");
        assert_ne!(first_hash, second_hash);
        assert!(verify_password(password, &first_hash));
        assert!(!verify_password("a different passphrase", &first_hash));
        assert!(!first_hash.contains(password));
    }

    #[test]
    fn password_bounds_are_enforced() {
        assert_eq!(
            validate_password("short"),
            Err(IdentityInputError::InvalidPassword)
        );
        assert!(validate_password("twelve chars!").is_ok());
        assert_eq!(
            validate_password(&"a".repeat(129)),
            Err(IdentityInputError::InvalidPassword)
        );
    }

    #[test]
    fn otp_is_six_digits_and_digest_is_bound_to_challenge() {
        let code = generate_otp();
        assert_eq!(code.len(), 6);
        assert!(code.bytes().all(|byte| byte.is_ascii_digit()));

        let pepper = [42_u8; 32];
        let digest = otp_digest(&pepper, "person@example.com", "challenge-1", "042019")
            .expect("valid OTP input");
        assert!(verify_otp(
            &pepper,
            "person@example.com",
            "challenge-1",
            "042019",
            &digest
        ));
        assert!(!verify_otp(
            &pepper,
            "person@example.com",
            "challenge-1",
            "042018",
            &digest
        ));
        assert!(!verify_otp(
            &pepper,
            "person@example.com",
            "challenge-2",
            "042019",
            &digest
        ));
        assert!(!verify_otp(
            &[42_u8; 16],
            "person@example.com",
            "challenge-1",
            "042019",
            &digest
        ));
        assert!(otp_digest(&[42_u8; 16], "person@example.com", "challenge-1", "042019").is_err());
    }
}
