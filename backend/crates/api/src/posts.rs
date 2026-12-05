//! Text posts, lifecycle state, and signed-in read authorization.

use serde::Serialize;
use sqlx::{Executor, PgPool, Postgres};

pub(crate) const MAX_POST_BODY_CHARS: usize = 2000;

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub(super) struct TextPost {
    #[schema(format = "uuid")]
    id: String,
    author_username: String,
    body: String,
    created_at_epoch: i64,
    updated_at_epoch: i64,
    archived: bool,
}

pub(super) fn valid_body(body: &str) -> Option<&str> {
    let trimmed = body.trim();
    (!trimmed.is_empty()
        && trimmed.chars().count() <= MAX_POST_BODY_CHARS
        && !trimmed.contains('\0'))
    .then_some(trimmed)
}

pub(super) async fn create(
    pool: &PgPool,
    author: &str,
    client_request_id: &str,
    body: &str,
) -> Result<Option<(TextPost, bool)>, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let created_id: Option<String> = sqlx::query_scalar(
        "INSERT INTO posts (author_user_id, client_request_id, body)
         VALUES ($1::uuid, $2::uuid, $3)
         ON CONFLICT (author_user_id, client_request_id) DO NOTHING
         RETURNING id::text",
    )
    .bind(author)
    .bind(client_request_id)
    .bind(body)
    .fetch_optional(&mut *transaction)
    .await?;

    let created = created_id.is_some();
    let post_id = match created_id {
        Some(id) => id,
        None => {
            sqlx::query_scalar(
                "SELECT id::text FROM posts WHERE author_user_id = $1::uuid AND client_request_id = $2::uuid",
            )
            .bind(author)
            .bind(client_request_id)
            .fetch_one(&mut *transaction)
            .await?
        }
    };
    let Some(post) = read(&mut *transaction, author, &post_id).await? else {
        transaction.rollback().await?;
        return Ok(None);
    };
    transaction.commit().await?;
    Ok(Some((post, created)))
}

pub(super) async fn read<'executor>(
    database: impl Executor<'executor, Database = Postgres>,
    viewer: &str,
    post_id: &str,
) -> Result<Option<TextPost>, sqlx::Error> {
    sqlx::query_as(
        "SELECT post.id::text AS id, profile.username_normalized AS author_username, post.body,
                extract(epoch FROM post.created_at)::bigint AS created_at_epoch,
                extract(epoch FROM post.updated_at)::bigint AS updated_at_epoch,
                post.archived_at IS NOT NULL AS archived
         FROM posts post
         JOIN app_users author ON author.id = post.author_user_id
         JOIN profiles profile ON profile.user_id = author.id
         WHERE post.id = $2::uuid AND post.deleted_at IS NULL
           AND author.account_status = 'active' AND author.email_verified_at IS NOT NULL
           AND (
               author.id = $1::uuid
               OR (
                   post.archived_at IS NULL
                   AND (
                       profile.visibility = 'public' OR EXISTS (
                           SELECT 1 FROM profile_follows f
                           WHERE f.follower_user_id = $1::uuid AND f.followed_user_id = author.id
                             AND f.accepted_at IS NOT NULL
                       )
                   )
                   AND NOT EXISTS (
                       SELECT 1 FROM profile_blocks b
                       WHERE (b.blocker_user_id = $1::uuid AND b.blocked_user_id = author.id)
                          OR (b.blocker_user_id = author.id AND b.blocked_user_id = $1::uuid)
                   )
               )
           )",
    )
    .bind(viewer)
    .bind(post_id)
    .fetch_optional(database)
    .await
}

pub(super) async fn edit(
    pool: &PgPool,
    author: &str,
    post_id: &str,
    body: &str,
) -> Result<bool, sqlx::Error> {
    let changed = sqlx::query(
        "UPDATE posts
         SET updated_at = CASE WHEN body <> $3 THEN now() ELSE updated_at END,
             body = $3
         WHERE author_user_id = $1::uuid AND id = $2::uuid
           AND deleted_at IS NULL AND archived_at IS NULL",
    )
    .bind(author)
    .bind(post_id)
    .bind(body)
    .execute(pool)
    .await?;
    Ok(changed.rows_affected() == 1)
}

pub(super) async fn set_archived(
    pool: &PgPool,
    author: &str,
    post_id: &str,
    archived: bool,
) -> Result<bool, sqlx::Error> {
    let changed = sqlx::query(
        "UPDATE posts
         SET updated_at = CASE WHEN (archived_at IS NOT NULL) <> $3 THEN now() ELSE updated_at END,
             archived_at = CASE WHEN $3 THEN COALESCE(archived_at, now()) END
         WHERE author_user_id = $1::uuid AND id = $2::uuid AND deleted_at IS NULL",
    )
    .bind(author)
    .bind(post_id)
    .bind(archived)
    .execute(pool)
    .await?;
    Ok(changed.rows_affected() == 1)
}

pub(super) async fn delete(
    pool: &PgPool,
    author: &str,
    post_id: &str,
) -> Result<bool, sqlx::Error> {
    let changed = sqlx::query(
        "UPDATE posts SET body = '', archived_at = NULL, deleted_at = COALESCE(deleted_at, now()),
             updated_at = CASE WHEN deleted_at IS NULL THEN now() ELSE updated_at END
         WHERE author_user_id = $1::uuid AND id = $2::uuid",
    )
    .bind(author)
    .bind(post_id)
    .execute(pool)
    .await?;
    Ok(changed.rows_affected() == 1)
}
