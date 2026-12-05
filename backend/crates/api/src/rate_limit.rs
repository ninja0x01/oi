//! Privacy-preserving PostgreSQL fixed-window limits for identity routes.

use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};

use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::PgPool;

type HmacSha256 = Hmac<Sha256>;
static CLEANUP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Returns whether a request is within its fixed-window budget. Only an HMAC
/// of a coarse peer network prefix and route scope is persisted.
pub async fn check(
    pool: &PgPool,
    peer: IpAddr,
    scope: &'static str,
    key: &[u8],
    limit: i32,
    window_seconds: i64,
) -> Result<bool, sqlx::Error> {
    let digest = subject_digest(peer, scope, key);
    let allowed: bool = sqlx::query_scalar(
        "INSERT INTO identity_rate_limits (scope, subject_digest, window_started_at, request_count) \
         VALUES ($1, $2, to_timestamp(floor(extract(epoch FROM now()) / $3) * $3), 1) \
         ON CONFLICT (scope, subject_digest) DO UPDATE SET \
           request_count = CASE \
             WHEN identity_rate_limits.window_started_at < EXCLUDED.window_started_at THEN 1 \
             ELSE identity_rate_limits.request_count + 1 END, \
           window_started_at = GREATEST(identity_rate_limits.window_started_at, EXCLUDED.window_started_at) \
         RETURNING request_count <= $4",
    )
    .bind(scope)
    .bind(digest.as_slice())
    .bind(window_seconds as f64)
    .bind(limit)
    .fetch_one(pool)
    .await?;
    if CLEANUP_COUNTER
        .fetch_add(1, Ordering::Relaxed)
        .is_multiple_of(1024)
    {
        sqlx::query(
            "DELETE FROM identity_rate_limits WHERE window_started_at < now() - interval '1 day'",
        )
        .execute(pool)
        .await?;
    }
    Ok(allowed)
}

pub fn decode_rate_limit_key(encoded: &str) -> Option<[u8; 32]> {
    crate::email_outbox::decode_outbox_key(encoded)
}

fn subject_digest(peer: IpAddr, scope: &str, key: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts keys of any size");
    mac.update(b"oi-identity-rate-limit-v1\0");
    mac.update(scope.as_bytes());
    mac.update(b"\0");
    match peer {
        IpAddr::V4(address) => {
            let octets = address.octets();
            mac.update(&[4, octets[0], octets[1], octets[2]]);
        }
        IpAddr::V6(address) => {
            if let Some(mapped) = address.to_ipv4_mapped() {
                let octets = mapped.octets();
                mac.update(&[4, octets[0], octets[1], octets[2]]);
            } else {
                mac.update(&[6]);
                mac.update(&address.octets()[..7]);
            }
        }
    }
    mac.finalize().into_bytes().into()
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    use super::subject_digest;

    #[test]
    fn rate_limit_digest_is_keyed_scoped_and_prefix_aggregated() {
        let first: IpAddr = Ipv4Addr::new(192, 0, 2, 10).into();
        let same_prefix: IpAddr = Ipv4Addr::new(192, 0, 2, 240).into();
        let other_prefix: IpAddr = Ipv4Addr::new(192, 0, 3, 10).into();
        assert_eq!(
            subject_digest(first, "register", &[7; 32]),
            subject_digest(same_prefix, "register", &[7; 32])
        );
        assert_ne!(
            subject_digest(first, "register", &[7; 32]),
            subject_digest(other_prefix, "register", &[7; 32])
        );
        assert_ne!(
            subject_digest(first, "register", &[7; 32]),
            subject_digest(first, "verify_email", &[7; 32])
        );
        assert_ne!(
            subject_digest(first, "register", &[7; 32]),
            subject_digest(first, "register", &[8; 32])
        );

        let ipv6_a: IpAddr = "2001:db8:abcd:1200::1".parse::<Ipv6Addr>().unwrap().into();
        let ipv6_b: IpAddr = "2001:db8:abcd:12ff::1".parse::<Ipv6Addr>().unwrap().into();
        assert_eq!(
            subject_digest(ipv6_a, "register", &[7; 32]),
            subject_digest(ipv6_b, "register", &[7; 32])
        );
    }
}
