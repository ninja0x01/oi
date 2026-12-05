use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    posts::{self, TextPost},
    profile_actor,
};

pub(super) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::default()
        .routes(routes!(create_post))
        .routes(routes!(read_post, edit_post, delete_post))
        .routes(routes!(archive_post, restore_post))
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

fn valid_body(body: &str) -> Result<&str, StatusCode> {
    posts::valid_body(body).ok_or(StatusCode::BAD_REQUEST)
}

fn validate_id(id: &str) -> Result<(), StatusCode> {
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

fn mutation_status(result: Result<bool, sqlx::Error>) -> Result<StatusCode, StatusCode> {
    if result.map_err(post_error)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

fn post_error(error: sqlx::Error) -> StatusCode {
    let sqlstate = error.as_database_error().and_then(|error| error.code());
    tracing::warn!(?sqlstate, "post database operation failed");
    StatusCode::SERVICE_UNAVAILABLE
}
