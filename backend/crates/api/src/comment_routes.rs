use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    comments::{self, Comment, CreateResult},
    post_routes::{mutation_status, parse_timestamp_cursor, post_error, validate_id},
    posts::valid_body,
    profile_actor,
};

pub(super) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::default()
        .routes(routes!(list_comments, create_comment))
        .routes(routes!(edit_comment, delete_comment))
}

#[derive(Deserialize)]
struct CommentQuery {
    parent_id: Option<String>,
    cursor: Option<String>,
    limit: Option<usize>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct CommentPage {
    #[schema(max_items = 50)]
    comments: Vec<Comment>,
    #[schema(required = true)]
    next_cursor: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/posts/{post_id}/comments", tag = "Comments",
    summary = "List top-level comments or direct replies to a visible parent",
    security(("access_token" = [])),
    params(
        ("post_id" = String, Path, format = "uuid"),
        ("parent_id" = Option<String>, Query, format = "uuid", description = "Omit for top-level comments"),
        ("cursor" = Option<String>, Query, description = "Use next_cursor from the previous page"),
        ("limit" = Option<u32>, Query, minimum = 1, maximum = 50, description = "Defaults to 20")
    ),
    responses(
        (status = 200, description = "Comments in chronological order", body = CommentPage),
        (status = 400, description = "Invalid identifier, cursor, or limit"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post or parent unavailable to the caller"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn list_comments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
    Query(query): Query<CommentQuery>,
) -> Result<Json<CommentPage>, StatusCode> {
    let viewer = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    let parent_id = query.parent_id.as_deref();
    if let Some(parent_id) = parent_id {
        validate_id(parent_id)?;
    }
    let after = query
        .cursor
        .as_deref()
        .map(parse_timestamp_cursor)
        .transpose()?;
    let limit = query.limit.unwrap_or(20);
    if !(1..=50).contains(&limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut comments = comments::list(
        &state.pool,
        &viewer,
        &post_id,
        parent_id,
        after,
        (limit + 1) as i64,
    )
    .await
    .map_err(post_error)?
    .ok_or(StatusCode::NOT_FOUND)?;
    let next_cursor = if comments.len() > limit {
        comments.truncate(limit);
        comments
            .last()
            .map(|last| format!("{}.{}", last.created_at_micros, last.id))
    } else {
        None
    };
    Ok(Json(CommentPage {
        comments,
        next_cursor,
    }))
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct CreateCommentRequest {
    #[schema(format = "uuid")]
    client_request_id: String,
    #[schema(format = "uuid")]
    parent_id: Option<String>,
    #[schema(min_length = 1, max_length = 2000)]
    body: String,
}

#[derive(Serialize, utoipa::ToSchema)]
struct CommentReceipt {
    #[schema(format = "uuid")]
    id: String,
}

#[utoipa::path(
    post, path = "/api/v1/posts/{post_id}/comments", tag = "Comments",
    summary = "Create a comment or reply with a retry-safe request ID",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid")),
    request_body = CreateCommentRequest,
    responses(
        (status = 201, description = "Comment created", body = CommentReceipt),
        (status = 200, description = "Existing comment for the request ID", body = CommentReceipt),
        (status = 400, description = "Invalid identifier, body, or JSON"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Post or parent unavailable to the caller"),
        (status = 409, description = "Request ID belongs to a deleted comment"),
        (status = 413, description = "JSON body exceeds 16 KiB"),
        (status = 415, description = "JSON content type required"),
        (status = 422, description = "Invalid request fields or maximum thread depth reached"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn create_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(post_id): Path<String>,
    Json(request): Json<CreateCommentRequest>,
) -> Result<(StatusCode, Json<CommentReceipt>), StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    validate_id(&request.client_request_id)?;
    if let Some(parent_id) = request.parent_id.as_deref() {
        validate_id(parent_id)?;
    }
    let body = valid_body(&request.body).ok_or(StatusCode::BAD_REQUEST)?;
    match comments::create(
        &state.pool,
        &actor,
        &post_id,
        request.parent_id.as_deref(),
        &request.client_request_id,
        body,
    )
    .await
    .map_err(post_error)?
    {
        CreateResult::Created(id) => Ok((StatusCode::CREATED, Json(CommentReceipt { id }))),
        CreateResult::Replay(id) => Ok((StatusCode::OK, Json(CommentReceipt { id }))),
        CreateResult::Unavailable => Err(StatusCode::NOT_FOUND),
        CreateResult::Conflict => Err(StatusCode::CONFLICT),
        CreateResult::DepthLimit => Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
}

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
struct EditCommentRequest {
    #[schema(min_length = 1, max_length = 2000)]
    body: String,
}

#[utoipa::path(
    patch, path = "/api/v1/posts/{post_id}/comments/{comment_id}", tag = "Comments",
    summary = "Replace the body of the caller’s visible comment",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid"), ("comment_id" = String, Path, format = "uuid")),
    request_body = EditCommentRequest,
    responses(
        (status = 204, description = "Comment updated"),
        (status = 400, description = "Invalid identifier, body, or JSON"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Comment unavailable for this operation"),
        (status = 413, description = "JSON body exceeds 16 KiB"),
        (status = 415, description = "JSON content type required"),
        (status = 422, description = "Invalid request fields"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn edit_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((post_id, comment_id)): Path<(String, String)>,
    Json(request): Json<EditCommentRequest>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    validate_id(&comment_id)?;
    let body = valid_body(&request.body).ok_or(StatusCode::BAD_REQUEST)?;
    mutation_status(comments::edit(&state.pool, &actor, &post_id, &comment_id, body).await)
}

#[utoipa::path(
    delete, path = "/api/v1/posts/{post_id}/comments/{comment_id}", tag = "Comments",
    summary = "Redact the caller’s comment while preserving the thread",
    security(("access_token" = [])),
    params(("post_id" = String, Path, format = "uuid"), ("comment_id" = String, Path, format = "uuid")),
    responses(
        (status = 204, description = "Comment removed"),
        (status = 400, description = "Invalid identifier"),
        (status = 401, description = "Valid access token required"),
        (status = 404, description = "Comment unavailable for this operation"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn delete_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((post_id, comment_id)): Path<(String, String)>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    validate_id(&post_id)?;
    validate_id(&comment_id)?;
    mutation_status(comments::delete(&state.pool, &actor, &post_id, &comment_id).await)
}
