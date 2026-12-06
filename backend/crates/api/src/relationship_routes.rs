use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{AppState, identity::normalize_username, mutes, profile_actor, relationships};

pub(super) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::default()
        .routes(routes!(request_follow, unfollow))
        .routes(routes!(list_follow_requests))
        .routes(routes!(accept_follow_request, reject_follow_request))
        .routes(routes!(remove_follower))
        .routes(routes!(list_muted_accounts))
        .routes(routes!(mute_account, unmute_account))
}

#[derive(Deserialize)]
struct UsernamePageQuery {
    after: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
struct FollowRequestPage {
    #[schema(max_items = 50)]
    usernames: Vec<String>,
    #[schema(required = true)]
    next_after: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/me/follow-requests", tag = "Relationships",
    summary = "List pending requests addressed to the caller",
    security(("access_token" = [])),
    params(("after" = Option<String>, Query, description = "Use the previous page’s next_after value")),
    responses(
        (status = 200, description = "Incoming pending follow requests", body = FollowRequestPage),
        (status = 400, description = "Invalid cursor"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn list_follow_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<UsernamePageQuery>,
) -> Result<Json<FollowRequestPage>, StatusCode> {
    let owner = profile_actor(&state, &headers).await?;
    let after = query
        .after
        .as_deref()
        .map(valid_username)
        .transpose()?
        .unwrap_or_default();
    let mut usernames = relationships::list_follow_requests(&state.pool, &owner, &after)
        .await
        .map_err(relationship_error)?;
    let next_after = if usernames.len() > relationships::REQUEST_PAGE_SIZE {
        usernames.truncate(relationships::REQUEST_PAGE_SIZE);
        usernames.last().cloned()
    } else {
        None
    };
    Ok(Json(FollowRequestPage {
        usernames,
        next_after,
    }))
}

fn valid_username(username: &str) -> Result<String, StatusCode> {
    normalize_username(username).map_err(|_| StatusCode::BAD_REQUEST)
}

fn relationship_error(_: sqlx::Error) -> StatusCode {
    tracing::warn!("relationship database operation failed");
    StatusCode::SERVICE_UNAVAILABLE
}

#[utoipa::path(
    put, path = "/api/v1/me/follows/{username}", tag = "Relationships",
    summary = "Request to follow an account",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn request_follow(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    relationships::request_follow(&state.pool, &actor, &username)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete, path = "/api/v1/me/follows/{username}", tag = "Relationships",
    summary = "Cancel an outgoing request or unfollow",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn unfollow(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    relationships::unfollow(&state.pool, &actor, &username)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put, path = "/api/v1/me/follow-requests/{username}", tag = "Relationships",
    summary = "Accept an incoming follow request",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn accept_follow_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    relationships::accept_follow_request(&state.pool, &actor, &username)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete, path = "/api/v1/me/follow-requests/{username}", tag = "Relationships",
    summary = "Reject an incoming follow request",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn reject_follow_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    relationships::remove_incoming_follow(&state.pool, &actor, &username, true)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete, path = "/api/v1/me/followers/{username}", tag = "Relationships",
    summary = "Remove an accepted follower",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn remove_follower(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    relationships::remove_incoming_follow(&state.pool, &actor, &username, false)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, utoipa::ToSchema)]
struct MutedAccountPage {
    #[schema(max_items = 50)]
    usernames: Vec<String>,
    #[schema(required = true)]
    next_after: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/me/mutes", tag = "Relationships",
    summary = "List the caller’s currently visible muted accounts",
    security(("access_token" = [])),
    params(("after" = Option<String>, Query, description = "Use the previous page’s next_after value")),
    responses(
        (status = 200, description = "Muted accounts currently visible to the caller", body = MutedAccountPage),
        (status = 400, description = "Invalid cursor"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn list_muted_accounts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<UsernamePageQuery>,
) -> Result<Json<MutedAccountPage>, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let after = query.after.as_deref().map(valid_username).transpose()?;
    let mut usernames =
        mutes::list_visible(&state.pool, &actor, after.as_deref().unwrap_or_default())
            .await
            .map_err(relationship_error)?;
    let next_after = if usernames.len() > mutes::MUTE_PAGE_SIZE {
        usernames.truncate(mutes::MUTE_PAGE_SIZE);
        usernames.last().cloned()
    } else {
        None
    };
    Ok(Json(MutedAccountPage {
        usernames,
        next_after,
    }))
}

#[utoipa::path(
    put, path = "/api/v1/me/mutes/{username}", tag = "Relationships",
    summary = "Mute an account in the caller’s following feed",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn mute_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    mutes::mute(&state.pool, &actor, &username)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete, path = "/api/v1/me/mutes/{username}", tag = "Relationships",
    summary = "Remove a mute from the caller’s following feed",
    security(("access_token" = [])),
    params(("username" = String, Path)),
    responses(
        (status = 204, description = "Generic acknowledgement"),
        (status = 400, description = "Invalid username"),
        (status = 401, description = "Valid access token required"),
        (status = 503, description = "Service unavailable")
    )
)]
async fn unmute_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let actor = profile_actor(&state, &headers).await?;
    let username = valid_username(&username)?;
    mutes::unmute(&state.pool, &actor, &username)
        .await
        .map_err(relationship_error)?;
    Ok(StatusCode::NO_CONTENT)
}
