use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    posts::{self, ReactionKind, ReactionSummary, TextPost},
    profile_actor,
};

pub(super) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::default()
        .routes(routes!(create_post))
        .routes(routes!(read_post, edit_post, delete_post))
        .routes(routes!(archive_post, restore_post))
        .routes(routes!(following_feed))
        .routes(routes!(read_reactions, put_reaction, delete_reaction))
}

const DEFAULT_FEED_LIMIT: usize = 20;
const MAX_FEED_LIMIT: usize = 50;

#[derive(Deserialize)]
struct FollowingFeedQuery {
    cursor: Option<String>,
    limit: Option<usize>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct FollowingFeedPage {
    #[schema(max_items = 50)]
    posts: Vec<TextPost>,
    #[schema(required = true)]
    next_cursor: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/feed/following", tag = "Feed",
    summary = "List the caller’s own and followed accounts’ posts in reverse chronological order",
    security(("access_token" = [])),
    params(
        ("limit" = Option<u32>, Query, minimum = 1, maximum = 50, description = "Defaults to 20"),
        ("cursor" = Option<String>, Query, description = "Pass next_cursor as returned by the previous page")
    ),
    responses(
        (status = 200, description = "Page of visible posts", body = FollowingFeedPage),
        (status = 400, description = "Invalid limit or cursor"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn following_feed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FollowingFeedQuery>,
) -> Result<Json<FollowingFeedPage>, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    let limit = query.limit.unwrap_or(DEFAULT_FEED_LIMIT);
    if !(1..=MAX_FEED_LIMIT).contains(&limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let before = query
        .cursor
        .as_deref()
        .map(parse_timestamp_cursor)
        .transpose()?;
    let mut rows = posts::following(&state.pool, &viewer, before, (limit + 1) as i64)
        .await
        .map_err(post_error)?;
    let next_cursor = if rows.len() > limit {
        rows.truncate(limit);
        rows.last()
            .map(|row| format!("{}.{}", row.created_at_micros, row.post.id))
    } else {
        None
    };
    Ok(Json(FollowingFeedPage {
        posts: rows.into_iter().map(|row| row.post).collect(),
        next_cursor,
    }))
}

pub(super) fn parse_timestamp_cursor(cursor: &str) -> Result<(i64, &str), StatusCode> {
    let (time, id) = cursor.split_once('.').ok_or(StatusCode::BAD_REQUEST)?;
    // The supported range extends from Unix epoch through the end of year 9999.
    let time: i64 = time
        .parse()
        .ok()
        .filter(|time| (0..=253_402_300_799_999_999).contains(time))
        .ok_or(StatusCode::BAD_REQUEST)?;
    validate_id(id)?;
    Ok((time, id))
}

#[derive(Deserialize, utoipa::ToSchema)]
struct CreatePostRequest {
    /// Generate once per compose operation. Reuse when retrying that operation.
    #[schema(format = "uuid")]
    client_request_id: String,
    #[schema(min_length = 1, max_length = 2000)]
    body: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
struct EditPostRequest {
    #[schema(min_length = 1, max_length = 2000)]
    body: String,
}

#[utoipa::path(
    post, path = "/api/v1/posts", tag = "Posts", summary = "Create a text post",
    request_body = CreatePostRequest,
    security(("access_token" = [])),
    responses(
        (status = 201, description = "New post", body = TextPost),
        (status = 200, description = "Existing post for this request ID", body = TextPost),
        (status = 400, description = "Invalid request ID, body, or JSON"),
        (status = 401, description = "Valid access token required"),
        (status = 409, description = "Request ID belongs to a deleted or unavailable post"),
        (status = 413, description = "JSON body exceeds 16 KiB"),
        (status = 415, description = "JSON content type required"),
        (status = 422, description = "JSON fields do not match the request schema"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn create_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreatePostRequest>,
) -> Result<(StatusCode, Json<TextPost>), StatusCode> {
    let author = profile_actor(&state, &headers).await?;
    validate_id(&request.client_request_id)?;
    let body = valid_body(&request.body)?;
    let (post, created) = posts::create(&state.pool, &author, &request.client_request_id, body)
        .await
        .map_err(post_error)?
        .ok_or(StatusCode::CONFLICT)?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(post)))
}

#[utoipa::path(
    get, path = "/api/v1/posts/{post_id}", tag = "Posts", summary = "Read a post visible to the caller",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 200, description = "Visible post", body = TextPost),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn read_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<Json<TextPost>, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    posts::read(&state.pool, &viewer, &post_id)
        .await
        .map_err(post_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[utoipa::path(
    patch, path = "/api/v1/posts/{post_id}", tag = "Posts", summary = "Replace the body of an active post",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    request_body = EditPostRequest,
    responses(
        (status = 204, description = "Request applied"),
        (status = 400, description = "Invalid post ID, body, or JSON"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable for this operation"),
        (status = 413, description = "JSON body exceeds 16 KiB"),
        (status = 415, description = "JSON content type required"),
        (status = 422, description = "JSON fields do not match the request schema"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn edit_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
    Json(request): Json<EditPostRequest>,
) -> Result<StatusCode, StatusCode> {
    let author = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    mutation_status(posts::edit(&state.pool, &author, &post_id, valid_body(&request.body)?).await)
}

#[utoipa::path(
    put, path = "/api/v1/posts/{post_id}/archive", tag = "Posts", summary = "Archive a post",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 204, description = "Request applied"),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable for this operation"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn archive_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let author = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    mutation_status(posts::set_archived(&state.pool, &author, &post_id, true).await)
}

#[utoipa::path(
    delete, path = "/api/v1/posts/{post_id}/archive", tag = "Posts", summary = "Restore an archived post",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 204, description = "Request applied"),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable for this operation"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn restore_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let author = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    mutation_status(posts::set_archived(&state.pool, &author, &post_id, false).await)
}

#[utoipa::path(
    delete, path = "/api/v1/posts/{post_id}", tag = "Posts", summary = "Delete a post and clear its body",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 204, description = "Request applied"),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable for this operation"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn delete_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let author = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    mutation_status(posts::delete(&state.pool, &author, &post_id).await)
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct PutReactionRequest {
    kind: ReactionKind,
}

#[utoipa::path(
    get, path = "/api/v1/posts/{post_id}/reactions", tag = "Reactions",
    summary = "Read reaction totals and the caller’s reaction on a visible active post",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 200, description = "Viewer-scoped reaction summary", body = ReactionSummary),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn read_reactions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<Json<ReactionSummary>, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    posts::reactions(&state.pool, &viewer, &post_id)
        .await
        .map_err(post_error)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[utoipa::path(
    put, path = "/api/v1/posts/{post_id}/reactions", tag = "Reactions",
    summary = "Set or replace the caller’s reaction on a visible active post",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    request_body = PutReactionRequest,
    responses(
        (status = 204, description = "Reaction saved"),
        (status = 400, description = "Invalid post ID or JSON"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post unavailable to the caller"),
        (status = 413, description = "JSON body exceeds 16 KiB"),
        (status = 415, description = "JSON content type required"),
        (status = 422, description = "Unsupported kind or request fields"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn put_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
    Json(request): Json<PutReactionRequest>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    mutation_status(posts::set_reaction(&state.pool, &actor, &post_id, request.kind).await)
}

#[utoipa::path(
    delete, path = "/api/v1/posts/{post_id}/reactions", tag = "Reactions",
    summary = "Clear the caller’s reaction",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid post ID"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn delete_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    posts::remove_reaction(&state.pool, &actor, &post_id)
        .await
        .map_err(post_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn valid_body(body: &str) -> Result<&str, StatusCode> {
    posts::valid_body(body).ok_or(StatusCode::BAD_REQUEST)
}

pub(super) fn validate_id(id: &str) -> Result<(), StatusCode> {
    if id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    {
        Ok(())
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

pub(super) fn mutation_status(result: Result<bool, sqlx::Error>) -> Result<StatusCode, StatusCode> {
    if result.map_err(post_error)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub(super) fn post_error(error: sqlx::Error) -> StatusCode {
    let sqlstate = error.as_database_error().and_then(|error| error.code());
    tracing::warn!(?sqlstate, "post database operation failed");
    StatusCode::SERVICE_UNAVAILABLE
}
