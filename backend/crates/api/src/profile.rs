//! Owner-only profile reads and updates.

use serde::Serialize;
use sqlx::PgPool;

#[derive(Serialize)]
pub struct Profile {
    pub username: String,
    pub display_name: String,
    pub biography: String,
    pub visibility: String,
    pub updated_at_epoch: i64,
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
