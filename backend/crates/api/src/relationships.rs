//! Directional follows and private follow requests.

use sqlx::PgPool;

use crate::profile::lock_profile_pair;

pub(crate) const REQUEST_PAGE_SIZE: usize = 50;

pub(crate) async fn request_follow(
    pool: &PgPool,
    follower: &str,
    username: &str,
) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let Some(target) = lock_profile_pair(&mut transaction, follower, username).await? else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO profile_follows (follower_user_id, followed_user_id, accepted_at)
         SELECT $1::uuid, p.user_id, CASE WHEN p.visibility = 'public' THEN now() END
         FROM profiles p JOIN app_users u ON u.id = p.user_id
         WHERE p.user_id = $2::uuid AND u.account_status = 'active' AND u.email_verified_at IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM profile_blocks b
               WHERE (b.blocker_user_id = $1::uuid AND b.blocked_user_id = p.user_id)
                  OR (b.blocker_user_id = p.user_id AND b.blocked_user_id = $1::uuid)
           )
         ON CONFLICT (follower_user_id, followed_user_id) DO NOTHING",
    )
    .bind(follower)
    .bind(&target)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

pub(crate) async fn accept_follow_request(
    pool: &PgPool,
    owner: &str,
    username: &str,
) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let Some(requester) = lock_profile_pair(&mut transaction, owner, username).await? else {
        return Ok(());
    };
    sqlx::query(
        "UPDATE profile_follows f SET accepted_at = now()
         FROM app_users u
         WHERE f.followed_user_id = $1::uuid AND f.follower_user_id = u.id
           AND u.id = $2::uuid AND f.accepted_at IS NULL
           AND u.account_status = 'active' AND u.email_verified_at IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM profile_blocks b
               WHERE (b.blocker_user_id = f.followed_user_id AND b.blocked_user_id = u.id)
                  OR (b.blocker_user_id = u.id AND b.blocked_user_id = f.followed_user_id)
           )",
    )
    .bind(owner)
    .bind(&requester)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

pub(crate) async fn list_follow_requests(
    pool: &PgPool,
    owner: &str,
    after: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT p.username_normalized
         FROM profile_follows f
         JOIN profiles p ON p.user_id = f.follower_user_id
         JOIN app_users u ON u.id = p.user_id
         WHERE f.followed_user_id = $1::uuid AND f.accepted_at IS NULL
           AND p.username_normalized > $2 AND u.account_status = 'active'
           AND u.email_verified_at IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM profile_blocks b
               WHERE (b.blocker_user_id = f.followed_user_id AND b.blocked_user_id = u.id)
                  OR (b.blocker_user_id = u.id AND b.blocked_user_id = f.followed_user_id)
           )
         ORDER BY p.username_normalized LIMIT $3",
    )
    .bind(owner)
    .bind(after)
    .bind((REQUEST_PAGE_SIZE + 1) as i64)
    .fetch_all(pool)
    .await
}

pub(crate) async fn unfollow(
    pool: &PgPool,
    follower: &str,
    username: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM profile_follows f USING profiles p
         WHERE f.follower_user_id = $1::uuid AND f.followed_user_id = p.user_id
           AND p.username_normalized = $2",
    )
    .bind(follower)
    .bind(username)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn remove_incoming_follow(
    pool: &PgPool,
    owner: &str,
    username: &str,
    pending: bool,
) -> Result<(), sqlx::Error> {
    // Reject a pending request or remove an accepted follower, depending on the route.
    sqlx::query(
        "DELETE FROM profile_follows f USING profiles p
         WHERE f.followed_user_id = $1::uuid AND f.follower_user_id = p.user_id
           AND p.username_normalized = $2 AND (f.accepted_at IS NULL) = $3",
    )
    .bind(owner)
    .bind(username)
    .bind(pending)
    .execute(pool)
    .await?;
    Ok(())
}
