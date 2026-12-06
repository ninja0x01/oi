//! Text posts, lifecycle state, and signed-in read authorization.

use serde::{Deserialize, Serialize};
use sqlx::{Executor, PgPool, Postgres};

pub(crate) const MAX_POST_BODY_CHARS: usize = 2000;

// Direct reads and interactions share the author and relationship checks.
macro_rules! post_audience {
    ($actor:literal) => {
        concat!(
            " AND (author.id = ",
            $actor,
            " OR profile.visibility = 'public' OR EXISTS (
                   SELECT 1 FROM profile_follows f
                   WHERE f.follower_user_id = ",
            $actor,
            " AND f.followed_user_id = author.id
                     AND f.accepted_at IS NOT NULL
               ))"
        )
    };
}

macro_rules! pair_unblocked {
    ($actor:literal, $target:literal) => {
        concat!(
            " AND NOT EXISTS (
                   SELECT 1 FROM profile_blocks b
                   WHERE (b.blocker_user_id = ",
            $actor,
            " AND b.blocked_user_id = ",
            $target,
            ")
                      OR (b.blocker_user_id = ",
            $target,
            " AND b.blocked_user_id = ",
            $actor,
            ")
               )"
        )
    };
}

macro_rules! visible_post_source {
    ($source:literal, $joins:expr) => {
        concat!(
            $source,
            " JOIN app_users author ON author.id = post.author_user_id
              JOIN profiles profile ON profile.user_id = author.id",
            $joins,
            " WHERE post.deleted_at IS NULL
                AND author.account_status = 'active' AND author.email_verified_at IS NOT NULL",
            pair_unblocked!("$1::uuid", "author.id")
        )
    };
}

pub(super) use {pair_unblocked, post_audience};

pub(super) async fn active_post<'executor>(
    database: impl Executor<'executor, Database = Postgres>,
    viewer: &str,
    post_id: &str,
    lock: bool,
) -> Result<bool, sqlx::Error> {
    let query = if lock {
        concat!(
            "SELECT post.id::text",
            visible_post_source!(" FROM posts post", ""),
            post_audience!("$1::uuid"),
            " AND post.id = $2::uuid AND post.archived_at IS NULL FOR SHARE OF post"
        )
    } else {
        concat!(
            "SELECT post.id::text",
            visible_post_source!(" FROM posts post", ""),
            post_audience!("$1::uuid"),
            " AND post.id = $2::uuid AND post.archived_at IS NULL"
        )
    };
    let id: Option<String> = sqlx::query_scalar(query)
        .bind(viewer)
        .bind(post_id)
        .fetch_optional(database)
        .await?;
    Ok(id.is_some())
}

macro_rules! select_visible_posts {
    ($extra_columns:literal, $source:literal, $filter:expr $(,)?) => {
        concat!(
            "SELECT post.id::text AS id, profile.username_normalized AS author_username, post.body,
                    extract(epoch FROM post.created_at)::bigint AS created_at_epoch,
                    extract(epoch FROM post.updated_at)::bigint AS updated_at_epoch,
                    post.archived_at IS NOT NULL AS archived",
            $extra_columns,
            visible_post_source!($source, ""),
            $filter
        )
    };
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub(super) struct TextPost {
    #[schema(format = "uuid")]
    pub(super) id: String,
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
    let query = select_visible_posts!(
        "",
        " FROM posts post",
        concat!(
            " AND post.id = $2::uuid AND (author.id = $1::uuid OR post.archived_at IS NULL)",
            post_audience!("$1::uuid")
        ),
    );
    sqlx::query_as(query)
        .bind(viewer)
        .bind(post_id)
        .fetch_optional(database)
        .await
}

#[derive(sqlx::FromRow)]
pub(super) struct FeedRow {
    #[sqlx(flatten)]
    pub(super) post: TextPost,
    pub(super) created_at_micros: i64,
}

pub(super) async fn following(
    pool: &PgPool,
    viewer: &str,
    before: Option<(i64, &str)>,
    limit: i64,
) -> Result<Vec<FeedRow>, sqlx::Error> {
    let query = select_visible_posts!(
        ", (extract(epoch FROM post.created_at) * 1000000)::bigint AS created_at_micros",
        " FROM (
             SELECT $1::uuid AS user_id
             UNION ALL
             SELECT f.followed_user_id FROM profile_follows f
             WHERE f.follower_user_id = $1::uuid AND f.accepted_at IS NOT NULL
               AND NOT EXISTS (
                   SELECT 1 FROM profile_mutes m
                   WHERE m.muter_user_id = f.follower_user_id AND m.muted_user_id = f.followed_user_id
               )
         ) eligible
         JOIN posts post ON post.author_user_id = eligible.user_id",
        " AND post.archived_at IS NULL
           AND ($2::bigint IS NULL OR (post.created_at, post.id) < (
                to_timestamp(($2::bigint / 1000000)::double precision)
                    + ($2::bigint % 1000000) * interval '1 microsecond',
                $3::uuid
           ))
         ORDER BY post.created_at DESC, post.id DESC
         LIMIT $4"
    );
    sqlx::query_as(query)
        .bind(viewer)
        .bind(before.map(|(time, _)| time))
        .bind(before.map(|(_, id)| id))
        .bind(limit)
        .fetch_all(pool)
        .await
}

#[derive(Clone, Copy, Deserialize, Serialize, sqlx::Type, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub(super) enum ReactionKind {
    Like,
    Love,
    Laugh,
    Celebrate,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub(super) struct ReactionSummary {
    #[schema(required = true)]
    viewer_reaction: Option<ReactionKind>,
    like_count: i64,
    love_count: i64,
    laugh_count: i64,
    celebrate_count: i64,
}

pub(super) async fn reactions(
    pool: &PgPool,
    viewer: &str,
    post_id: &str,
) -> Result<Option<ReactionSummary>, sqlx::Error> {
    let query = concat!(
        "SELECT summary.*",
        visible_post_source!(
            " FROM posts post",
            concat!(
                " CROSS JOIN LATERAL (
                      SELECT max(r.kind) FILTER (WHERE reactor.id = $1::uuid) AS viewer_reaction,
                             count(*) FILTER (WHERE r.kind = 'like') AS like_count,
                             count(*) FILTER (WHERE r.kind = 'love') AS love_count,
                             count(*) FILTER (WHERE r.kind = 'laugh') AS laugh_count,
                             count(*) FILTER (WHERE r.kind = 'celebrate') AS celebrate_count
                      FROM post_reactions r JOIN app_users reactor ON reactor.id = r.reactor_user_id
                      WHERE r.post_id = post.id
                        AND reactor.account_status = 'active' AND reactor.email_verified_at IS NOT NULL",
                post_audience!("reactor.id"),
                pair_unblocked!("reactor.id", "author.id"),
                pair_unblocked!("$1::uuid", "reactor.id"),
                ") summary"
            )
        ),
        post_audience!("$1::uuid"),
        " AND post.id = $2::uuid AND post.archived_at IS NULL"
    );
    sqlx::query_as(query)
        .bind(viewer)
        .bind(post_id)
        .fetch_optional(pool)
        .await
}

pub(super) async fn set_reaction(
    pool: &PgPool,
    actor: &str,
    post_id: &str,
    kind: ReactionKind,
) -> Result<bool, sqlx::Error> {
    // Share-lock the post through the upsert so a concurrent delete cannot leave a reaction behind.
    let query = concat!(
        "INSERT INTO post_reactions (post_id, reactor_user_id, kind)
         SELECT post.id, $1::uuid, $3",
        visible_post_source!(" FROM posts post", ""),
        post_audience!("$1::uuid"),
        " AND post.id = $2::uuid AND post.archived_at IS NULL
          FOR SHARE OF post
          ON CONFLICT (post_id, reactor_user_id) DO UPDATE SET kind = excluded.kind"
    );
    let result = sqlx::query(query)
        .bind(actor)
        .bind(post_id)
        .bind(kind)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub(super) async fn remove_reaction(
    pool: &PgPool,
    actor: &str,
    post_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM post_reactions WHERE reactor_user_id = $1::uuid AND post_id = $2::uuid",
    )
    .bind(actor)
    .bind(post_id)
    .execute(pool)
    .await?;
    Ok(())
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
    let mut transaction = pool
        .begin_with("BEGIN ISOLATION LEVEL READ COMMITTED")
        .await?;
    let changed = sqlx::query(
        "UPDATE posts SET body = '', archived_at = NULL, deleted_at = COALESCE(deleted_at, now()),
             updated_at = CASE WHEN deleted_at IS NULL THEN now() ELSE updated_at END
         WHERE author_user_id = $1::uuid AND id = $2::uuid",
    )
    .bind(author)
    .bind(post_id)
    .execute(&mut *transaction)
    .await?;
    let removed = changed.rows_affected() == 1;
    if removed {
        // The update holds the post lock. A fresh statement snapshot sees reactions
        // that committed while the update waited for that lock.
        sqlx::query("DELETE FROM post_reactions WHERE post_id = $1::uuid")
            .bind(post_id)
            .execute(&mut *transaction)
            .await?;
        sqlx::query("DELETE FROM post_comments WHERE post_id = $1::uuid")
            .bind(post_id)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(removed)
}
