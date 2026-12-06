//! Private preferences that suppress authors in the following feed.

use sqlx::PgPool;

pub(crate) const MUTE_PAGE_SIZE: usize = 50;

// Writes and settings reads use the same discoverability rules.
macro_rules! mute_target {
    ($query:literal, $tail:literal) => {
        concat!(
            $query,
            " AND u.account_status = 'active' AND u.email_verified_at IS NOT NULL
              AND (p.visibility = 'public' OR EXISTS (
                  SELECT 1 FROM profile_follows f
                  WHERE f.follower_user_id = $1::uuid AND f.followed_user_id = p.user_id
                    AND f.accepted_at IS NOT NULL
              ))
              AND NOT EXISTS (
                  SELECT 1 FROM profile_blocks b
                  WHERE (b.blocker_user_id = $1::uuid AND b.blocked_user_id = p.user_id)
                     OR (b.blocker_user_id = p.user_id AND b.blocked_user_id = $1::uuid)
              )",
            $tail
        )
    };
}

pub(crate) async fn mute(pool: &PgPool, actor: &str, username: &str) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let Some(target) = crate::profile::lock_profile_pair(&mut transaction, actor, username).await?
    else {
        return Ok(());
    };
    sqlx::query(mute_target!(
        "INSERT INTO profile_mutes (muter_user_id, muted_user_id)
         SELECT $1::uuid, p.user_id
         FROM profiles p JOIN app_users u ON u.id = p.user_id
         WHERE p.user_id = $2::uuid",
        " ON CONFLICT (muter_user_id, muted_user_id) DO NOTHING"
    ))
    .bind(actor)
    .bind(target)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

pub(crate) async fn unmute(pool: &PgPool, actor: &str, username: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM profile_mutes m USING profiles p
         WHERE m.muter_user_id = $1::uuid AND m.muted_user_id = p.user_id
           AND p.username_normalized = $2",
    )
    .bind(actor)
    .bind(username)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn list_visible(
    pool: &PgPool,
    actor: &str,
    after: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(mute_target!(
        "SELECT p.username_normalized
         FROM profile_mutes m
         JOIN profiles p ON p.user_id = m.muted_user_id
         JOIN app_users u ON u.id = p.user_id
         WHERE m.muter_user_id = $1::uuid AND p.username_normalized > $2",
        " ORDER BY p.username_normalized LIMIT $3"
    ))
    .bind(actor)
    .bind(after)
    .bind((MUTE_PAGE_SIZE + 1) as i64)
    .fetch_all(pool)
    .await
}
