//! Profile fields, signed-in visibility, and account blocks.

use serde::Serialize;
use sqlx::{PgPool, Postgres, Transaction};

#[derive(Serialize, utoipa::ToSchema)]
pub struct Profile {
    pub username: String,
    pub display_name: String,
    pub biography: String,
    pub visibility: String,
    pub updated_at_epoch: i64,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct PublicProfile {
    pub username: String,
    pub display_name: String,
    pub biography: String,
    pub is_self: bool,
    /// Null when the viewer has no outgoing follow, false while it is pending.
    #[schema(required = true)]
    pub follow_accepted: Option<bool>,
}

pub const BLOCK_PAGE_SIZE: usize = 50;

pub async fn list_visible_blocks(
    pool: &PgPool,
    owner: &str,
    after: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT p.username_normalized
         FROM profile_blocks b
         JOIN profiles p ON p.user_id = b.blocked_user_id
         JOIN app_users u ON u.id = b.blocked_user_id
         WHERE b.blocker_user_id = $1::uuid AND p.username_normalized > $2
           AND p.visibility = 'public' AND u.account_status = 'active'
           AND u.email_verified_at IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM profile_blocks reverse
               WHERE reverse.blocker_user_id = b.blocked_user_id
                 AND reverse.blocked_user_id = b.blocker_user_id
           )
         ORDER BY p.username_normalized LIMIT $3",
    )
    .bind(owner)
    .bind(after)
    .bind((BLOCK_PAGE_SIZE + 1) as i64)
    .fetch_all(pool)
    .await
}

pub async fn get_public_profile(
    pool: &PgPool,
    viewer: &str,
    username: &str,
) -> Result<Option<PublicProfile>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.username_normalized AS username, p.display_name, p.biography,
                p.user_id = $2::uuid AS is_self,
                CASE WHEN f.follower_user_id IS NOT NULL THEN f.accepted_at IS NOT NULL END AS follow_accepted
         FROM profiles p JOIN app_users u ON u.id = p.user_id
         LEFT JOIN profile_follows f ON f.follower_user_id = $2::uuid AND f.followed_user_id = p.user_id
         WHERE p.username_normalized = $1 AND p.visibility = 'public'
           AND u.account_status = 'active' AND u.email_verified_at IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM profile_blocks b
               WHERE (b.blocker_user_id = $2::uuid AND b.blocked_user_id = p.user_id)
                  OR (b.blocker_user_id = p.user_id AND b.blocked_user_id = $2::uuid)
           )",
    )
    .bind(username)
    .bind(viewer)
    .fetch_optional(pool)
    .await
}

pub async fn block_profile(pool: &PgPool, viewer: &str, username: &str) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let Some(target) = lock_profile_pair(&mut transaction, viewer, username).await? else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO profile_blocks (blocker_user_id, blocked_user_id) VALUES ($1::uuid, $2::uuid)
         ON CONFLICT (blocker_user_id, blocked_user_id) DO NOTHING",
    )
    .bind(viewer)
    .bind(&target)
    .execute(&mut *transaction)
    .await?;
    sqlx::query(
        "DELETE FROM profile_follows
         WHERE (follower_user_id = $1::uuid AND followed_user_id = $2::uuid)
            OR (follower_user_id = $2::uuid AND followed_user_id = $1::uuid)",
    )
    .bind(viewer)
    .bind(&target)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await
}

/// Lock both profiles in a consistent order before a block, follow, or
/// approval checks and modifies the relationship. Profile edits use these same rows.
pub(crate) async fn lock_profile_pair(
    transaction: &mut Transaction<'_, Postgres>,
    actor: &str,
    username: &str,
) -> Result<Option<String>, sqlx::Error> {
    let profiles: Vec<String> = sqlx::query_scalar(
        "SELECT user_id::text FROM profiles
         WHERE user_id = $1::uuid OR username_normalized = $2
         ORDER BY user_id FOR UPDATE",
    )
    .bind(actor)
    .bind(username)
    .fetch_all(&mut **transaction)
    .await?;
    Ok(if profiles.len() == 2 {
        profiles.into_iter().find(|id| id != actor)
    } else {
        None
    })
}

pub async fn unblock_profile(
    pool: &PgPool,
    viewer: &str,
    username: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM profile_blocks b USING profiles p
         WHERE b.blocker_user_id = $1::uuid
           AND b.blocked_user_id = p.user_id AND p.username_normalized = $2",
    )
    .bind(viewer)
    .bind(username)
    .execute(pool)
    .await?;
    Ok(())
}

pub fn validate_profile(display_name: &str, biography: &str, visibility: &str) -> bool {
    display_name.chars().count() <= 60
        && biography.chars().count() <= 300
        && !display_name.contains('\0')
        && !biography.contains('\0')
        && matches!(visibility, "private" | "public")
}

pub async fn get_own_profile(pool: &PgPool, user_id: &str) -> Result<Option<Profile>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT username_normalized, display_name, biography, visibility, \
                extract(epoch FROM updated_at)::bigint AS updated_at_epoch \
         FROM profiles WHERE user_id = $1::uuid",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.map(|row| {
        use sqlx::Row;
        Ok(Profile {
            username: row.try_get("username_normalized")?,
            display_name: row.try_get("display_name")?,
            biography: row.try_get("biography")?,
            visibility: row.try_get("visibility")?,
            updated_at_epoch: row.try_get("updated_at_epoch")?,
        })
    })
    .transpose()
}

pub async fn update_own_profile(
    pool: &PgPool,
    user_id: &str,
    display_name: &str,
    biography: &str,
    visibility: &str,
) -> Result<Option<Profile>, sqlx::Error> {
    let row = sqlx::query(
        "UPDATE profiles SET display_name = $1, biography = $2, visibility = $3, updated_at = now() \
         WHERE user_id = $4::uuid \
         RETURNING username_normalized, display_name, biography, visibility, \
                   extract(epoch FROM updated_at)::bigint AS updated_at_epoch",
    )
    .bind(display_name.trim())
    .bind(biography.trim())
    .bind(visibility)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.map(|row| {
        use sqlx::Row;
        Ok(Profile {
            username: row.try_get("username_normalized")?,
            display_name: row.try_get("display_name")?,
            biography: row.try_get("biography")?,
            visibility: row.try_get("visibility")?,
            updated_at_epoch: row.try_get("updated_at_epoch")?,
        })
    })
    .transpose()
}

#[cfg(test)]
mod tests {
    use super::validate_profile;

    #[test]
    fn profile_bounds_and_visibility_are_enforced() {
        assert!(validate_profile("OI", "A private profile", "private"));
        assert!(validate_profile("", "", "public"));
        assert!(!validate_profile(&"x".repeat(61), "", "private"));
        assert!(!validate_profile("", &"x".repeat(301), "private"));
        assert!(!validate_profile("", "", "friends"));
        assert!(!validate_profile("bad\0name", "", "private"));
    }
}
