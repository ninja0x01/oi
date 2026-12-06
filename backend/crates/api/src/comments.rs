//! Threaded comments and their visibility and redaction rules.

use serde::Serialize;
use sqlx::{PgPool, Postgres, Transaction};

use crate::posts::{self, pair_unblocked, post_audience};

const MAX_DEPTH: i16 = 7;

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub(super) struct Comment {
    #[schema(format = "uuid")]
    pub(super) id: String,
    #[schema(format = "uuid", required = true)]
    parent_id: Option<String>,
    #[schema(required = true)]
    author_username: Option<String>,
    #[schema(required = true)]
    body: Option<String>,
    deleted: bool,
    depth: i16,
    created_at_epoch: i64,
    updated_at_epoch: i64,
    #[serde(skip)]
    pub(super) created_at_micros: i64,
}

macro_rules! select_comment {
    ($tail:expr) => {
        concat!(
            "SELECT c.id::text, c.parent_id::text,
                    CASE WHEN c.deleted_at IS NULL THEN commenter.username_normalized END AS author_username,
                    CASE WHEN c.deleted_at IS NULL THEN c.body END AS body,
                    c.deleted_at IS NOT NULL AS deleted, c.depth,
                    floor(extract(epoch FROM c.created_at))::bigint AS created_at_epoch,
                    floor(extract(epoch FROM c.updated_at))::bigint AS updated_at_epoch,
                    (extract(epoch FROM c.created_at) * 1000000)::bigint AS created_at_micros
             FROM post_comments c
             LEFT JOIN profiles commenter ON commenter.user_id = c.author_user_id ",
            $tail
        )
    };
}

// Keep tombstones available as thread structure. Author eligibility is still
// checked for tombstones whose account exists. Hard-deleted accounts have no ID.
macro_rules! comment_visible {
    ($commenter:literal) => {
        concat!(
            "(",
            $commenter,
            " IS NULL OR EXISTS (
                SELECT 1 FROM app_users creator JOIN profiles creator_profile ON creator_profile.user_id = creator.id
                WHERE creator.id = ",
            $commenter,
            " AND creator.account_status = 'active' AND creator.email_verified_at IS NOT NULL",
            post_audience!("creator.id"),
            pair_unblocked!("creator.id", "author.id"),
            pair_unblocked!("$1::uuid", "creator.id"),
            "))"
        )
    };
}

async fn visible_parent(
    transaction: &mut Transaction<'_, Postgres>,
    viewer: &str,
    post_id: &str,
    parent: &str,
) -> Result<Option<i16>, sqlx::Error> {
    let query = concat!(
        "WITH RECURSIVE ancestry AS (
             SELECT id, parent_id, author_user_id FROM post_comments
             WHERE id = $3::uuid AND post_id = $2::uuid
             UNION
             SELECT c.id, c.parent_id, c.author_user_id FROM post_comments c
             JOIN ancestry a ON a.parent_id = c.id
             WHERE c.post_id = $2::uuid
         )
         SELECT parent.depth
         FROM post_comments parent JOIN posts post ON post.id = parent.post_id
         JOIN app_users author ON author.id = post.author_user_id
         JOIN profiles profile ON profile.user_id = author.id
         WHERE post.id = $2::uuid AND parent.id = $3::uuid
           AND NOT EXISTS (SELECT 1 FROM ancestry a WHERE NOT ",
        comment_visible!("a.author_user_id"),
        ")"
    );
    sqlx::query_scalar(query)
        .bind(viewer)
        .bind(post_id)
        .bind(parent)
        .fetch_optional(&mut **transaction)
        .await
}

pub(super) async fn list(
    pool: &PgPool,
    viewer: &str,
    post_id: &str,
    parent_id: Option<&str>,
    after: Option<(i64, &str)>,
    limit: i64,
) -> Result<Option<Vec<Comment>>, sqlx::Error> {
    let mut transaction = pool
        .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .await?;
    if !posts::active_post(&mut *transaction, viewer, post_id, false).await? {
        return Ok(None);
    }
    if let Some(parent_id) = parent_id
        && visible_parent(&mut transaction, viewer, post_id, parent_id)
            .await?
            .is_none()
    {
        return Ok(None);
    }
    let query = select_comment!(concat!(
        "JOIN posts post ON post.id = c.post_id
         JOIN app_users author ON author.id = post.author_user_id
         JOIN profiles profile ON profile.user_id = author.id
         WHERE c.post_id = $2::uuid
           AND (c.parent_id = $3::uuid OR ($3::uuid IS NULL AND c.parent_id IS NULL))
           AND ($4::bigint IS NULL OR (c.created_at, c.id) > (
                to_timestamp(($4::bigint / 1000000)::double precision)
                    + ($4::bigint % 1000000) * interval '1 microsecond',
                $5::uuid
           ))
           AND ",
        comment_visible!("c.author_user_id"),
        " ORDER BY c.created_at, c.id LIMIT $6"
    ));
    let comments = sqlx::query_as(query)
        .bind(viewer)
        .bind(post_id)
        .bind(parent_id)
        .bind(after.map(|(time, _)| time))
        .bind(after.map(|(_, id)| id))
        .bind(limit)
        .fetch_all(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Some(comments))
}

pub(super) enum CreateResult {
    Created(String),
    Replay(String),
    Unavailable,
    Conflict,
    DepthLimit,
}

#[derive(sqlx::FromRow)]
struct SavedComment {
    id: String,
    parent_id: Option<String>,
    deleted: bool,
}

async fn saved_comment(
    transaction: &mut Transaction<'_, Postgres>,
    actor: &str,
    post_id: &str,
    request_id: &str,
) -> Result<Option<SavedComment>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id::text, parent_id::text, deleted_at IS NOT NULL AS deleted FROM post_comments
         WHERE author_user_id = $1::uuid AND post_id = $2::uuid AND client_request_id = $3::uuid",
    )
    .bind(actor)
    .bind(post_id)
    .bind(request_id)
    .fetch_optional(&mut **transaction)
    .await
}

async fn replay(
    transaction: &mut Transaction<'_, Postgres>,
    actor: &str,
    post_id: &str,
    existing: SavedComment,
) -> Result<CreateResult, sqlx::Error> {
    if existing.deleted {
        return Ok(CreateResult::Conflict);
    }
    if let Some(parent_id) = existing.parent_id.as_deref()
        && visible_parent(transaction, actor, post_id, parent_id)
            .await?
            .is_none()
    {
        return Ok(CreateResult::Unavailable);
    }
    Ok(CreateResult::Replay(existing.id))
}

pub(super) async fn create(
    pool: &PgPool,
    actor: &str,
    post_id: &str,
    parent_id: Option<&str>,
    request_id: &str,
    body: &str,
) -> Result<CreateResult, sqlx::Error> {
    let mut transaction = pool
        .begin_with("BEGIN ISOLATION LEVEL READ COMMITTED")
        .await?;
    if !posts::active_post(&mut *transaction, actor, post_id, true).await? {
        return Ok(CreateResult::Unavailable);
    }
    if let Some(existing) = saved_comment(&mut transaction, actor, post_id, request_id).await? {
        return replay(&mut transaction, actor, post_id, existing).await;
    }
    let depth = if let Some(parent_id) = parent_id {
        let present: Option<String> = sqlx::query_scalar(
            "SELECT id::text FROM post_comments
             WHERE post_id = $1::uuid AND id = $2::uuid AND deleted_at IS NULL FOR SHARE",
        )
        .bind(post_id)
        .bind(parent_id)
        .fetch_optional(&mut *transaction)
        .await?;
        if present.is_none() {
            return Ok(CreateResult::Unavailable);
        }
        let Some(parent_depth) =
            visible_parent(&mut transaction, actor, post_id, parent_id).await?
        else {
            return Ok(CreateResult::Unavailable);
        };
        if parent_depth >= MAX_DEPTH {
            return Ok(CreateResult::DepthLimit);
        }
        parent_depth + 1
    } else {
        0
    };
    let created: Option<String> = sqlx::query_scalar(
        "INSERT INTO post_comments (author_user_id, post_id, parent_id, client_request_id, body, depth)
         VALUES ($1::uuid, $2::uuid, $3::uuid, $4::uuid, $5, $6)
         ON CONFLICT (post_id, author_user_id, client_request_id) DO NOTHING
         RETURNING id::text",
    )
    .bind(actor)
    .bind(post_id)
    .bind(parent_id)
    .bind(request_id)
    .bind(body)
    .bind(depth)
    .fetch_optional(&mut *transaction)
    .await?;
    if let Some(id) = created {
        transaction.commit().await?;
        return Ok(CreateResult::Created(id));
    }
    match saved_comment(&mut transaction, actor, post_id, request_id).await? {
        Some(existing) => replay(&mut transaction, actor, post_id, existing).await,
        None => Ok(CreateResult::Conflict),
    }
}

pub(super) async fn edit(
    pool: &PgPool,
    actor: &str,
    post_id: &str,
    comment_id: &str,
    body: &str,
) -> Result<bool, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    if !posts::active_post(&mut *transaction, actor, post_id, true).await?
        || visible_parent(&mut transaction, actor, post_id, comment_id)
            .await?
            .is_none()
    {
        return Ok(false);
    }
    let changed = sqlx::query(
        "UPDATE post_comments
         SET updated_at = CASE WHEN body <> $4 THEN now() ELSE updated_at END, body = $4
         WHERE author_user_id = $1::uuid AND post_id = $2::uuid AND id = $3::uuid AND deleted_at IS NULL",
    )
    .bind(actor)
    .bind(post_id)
    .bind(comment_id)
    .bind(body)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(changed.rows_affected() == 1)
}

pub(super) async fn delete(
    pool: &PgPool,
    actor: &str,
    post_id: &str,
    comment_id: &str,
) -> Result<bool, sqlx::Error> {
    let changed = sqlx::query(
        "UPDATE post_comments
         SET body = '', updated_at = CASE WHEN deleted_at IS NULL THEN now() ELSE updated_at END,
             deleted_at = COALESCE(deleted_at, now())
         WHERE author_user_id = $1::uuid AND post_id = $2::uuid AND id = $3::uuid",
    )
    .bind(actor)
    .bind(post_id)
    .bind(comment_id)
    .execute(pool)
    .await?;
    Ok(changed.rows_affected() == 1)
}
