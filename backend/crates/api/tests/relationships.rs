use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::Response,
};
use oi_api::{application, database, identity, sessions};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const TEST_PASSWORD: &str = "a disposable relationship test passphrase";

async fn account(pool: &PgPool, username: &str, visibility: &str, password_hash: &str) -> String {
    let email = format!("{username}@example.test");
    sqlx::query(
        "WITH created AS (
           INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
           VALUES ($1, $2, 'active', now()) RETURNING id
         )
         INSERT INTO profiles (user_id, username_normalized, visibility)
         SELECT id, $3, $4 FROM created",
    )
    .bind(&email)
    .bind(password_hash)
    .bind(username)
    .bind(visibility)
    .execute(pool)
    .await
    .unwrap();
    sessions::login(pool, &email, TEST_PASSWORD.to_owned(), None)
        .await
        .unwrap()
        .unwrap()
        .access_token
}

async fn request(
    api: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    status: StatusCode,
) -> Vec<u8> {
    let response = send(api, method, path, token, None).await;
    assert_eq!(response.status(), status, "{method} {path}");
    to_bytes(response.into_body(), 16 * 1024)
        .await
        .unwrap()
        .to_vec()
}

async fn send(
    api: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    payload: Option<Value>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(path);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = if let Some(payload) = payload {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from(payload.to_string())
    } else {
        Body::empty()
    };
    let response = api
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    response
}

async fn follows(pool: &PgPool, follower: &str, target: &str) -> Option<bool> {
    sqlx::query_scalar(
        "SELECT f.accepted_at IS NOT NULL FROM profile_follows f
         JOIN profiles viewer ON viewer.user_id = f.follower_user_id
         JOIN profiles target ON target.user_id = f.followed_user_id
         WHERE viewer.username_normalized = $1 AND target.username_normalized = $2",
    )
    .bind(follower)
    .bind(target)
    .fetch_optional(pool)
    .await
    .unwrap()
}

async fn post_payload(response: Response) -> Value {
    let body = to_bytes(response.into_body(), 16 * 1024).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn following_feed_pages_recheck_access_and_keep_timestamp_order() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let viewer = account(&pool, "feed.viewer.qa", "private", &hash).await;
    let private = account(&pool, "feed.private.qa", "private", &hash).await;
    let public = account(&pool, "feed.public.qa", "public", &hash).await;
    account(&pool, "feed.stranger.qa", "public", &hash).await;
    let feed = "/api/v1/feed/following";
    let ok = StatusCode::NO_CONTENT;

    sqlx::query(
        "INSERT INTO posts (id, author_user_id, client_request_id, body, created_at, archived_at, deleted_at)
         SELECT keys.id, p.user_id, keys.id, fixture.body,
                TIMESTAMPTZ '2026-01-01T00:00:00Z' + fixture.micros * INTERVAL '1 microsecond',
                CASE WHEN fixture.lifecycle = 'archived' THEN now() END,
                CASE WHEN fixture.lifecycle = 'deleted' THEN now() END
         FROM (VALUES
             ('feed.viewer.qa', 7, 2, 'Viewer newest', 'active'),
             ('feed.public.qa', 6, 1, 'Public first tie', 'active'),
             ('feed.private.qa', 5, 1, 'Private second tie', 'active'),
             ('feed.private.qa', 4, 0, 'Private older', 'active'),
             ('feed.public.qa', 3, 0, 'Public older', 'active'),
             ('feed.stranger.qa', 9, 3, 'Unfollowed', 'active'),
             ('feed.viewer.qa', 8, 3, 'Archived', 'archived'),
             ('feed.viewer.qa', 10, 3, '', 'deleted')
         ) AS fixture(username, seq, micros, body, lifecycle)
         JOIN profiles p ON p.username_normalized = fixture.username
         CROSS JOIN LATERAL (
             SELECT ('11111111-1111-4111-8111-' || lpad(fixture.seq::text, 12, '0'))::uuid AS id
         ) keys",
    )
    .execute(&pool)
    .await
    .unwrap();

    request(&api, "GET", feed, None, StatusCode::UNAUTHORIZED).await;
    for query in [
        "limit=0",
        "limit=51",
        "cursor=garbage",
        "cursor=9223372036854775808.bad",
    ] {
        request(
            &api,
            "GET",
            &format!("{feed}?{query}"),
            Some(&viewer),
            StatusCode::BAD_REQUEST,
        )
        .await;
    }
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/feed.public.qa",
        Some(&viewer),
        ok,
    )
    .await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/feed.private.qa",
        Some(&viewer),
        ok,
    )
    .await;
    let before_approval = feed_page(&api, feed, &viewer).await;
    assert_eq!(
        feed_bodies(&before_approval),
        ["Viewer newest", "Public first tie", "Public older"]
    );
    assert!(before_approval["next_cursor"].is_null());
    request(
        &api,
        "PUT",
        "/api/v1/me/follow-requests/feed.viewer.qa",
        Some(&private),
        ok,
    )
    .await;

    let first = feed_page(&api, &format!("{feed}?limit=2"), &viewer).await;
    assert_eq!(feed_bodies(&first), ["Viewer newest", "Public first tie"]);
    let cursor = first["next_cursor"].as_str().unwrap();
    let next_url = format!("{feed}?cursor={cursor}&limit=2");
    let second = feed_page(&api, &next_url, &viewer).await;
    assert_eq!(
        feed_bodies(&second),
        ["Private second tie", "Private older"]
    );
    assert_eq!(feed_page(&api, &next_url, &viewer).await, second);
    let private_mute = "/api/v1/me/mutes/feed.private.qa";
    request(&api, "PUT", private_mute, Some(&viewer), ok).await;
    assert_eq!(
        feed_bodies(&feed_page(&api, &next_url, &viewer).await),
        ["Public older"]
    );
    let private_post_id = second["posts"][0]["id"].as_str().unwrap();
    request(
        &api,
        "GET",
        &format!("/api/v1/posts/{private_post_id}"),
        Some(&viewer),
        StatusCode::OK,
    )
    .await;
    request(&api, "DELETE", private_mute, Some(&viewer), ok).await;
    assert_eq!(feed_page(&api, &next_url, &viewer).await, second);

    let boundary_mute = "/api/v1/me/mutes/feed.public.qa";
    request(&api, "PUT", boundary_mute, Some(&viewer), ok).await;
    let without_boundary_author = feed_page(&api, &next_url, &viewer).await;
    assert_eq!(without_boundary_author["posts"], second["posts"]);
    assert!(without_boundary_author["next_cursor"].is_null());
    assert_eq!(
        feed_bodies(&feed_page(&api, feed, &viewer).await),
        ["Viewer newest", "Private second tie", "Private older"]
    );
    request(&api, "DELETE", boundary_mute, Some(&viewer), ok).await;
    let last_url = format!("{feed}?cursor={}", second["next_cursor"].as_str().unwrap());
    let last = feed_page(&api, &last_url, &viewer).await;
    assert_eq!(feed_bodies(&last), ["Public older"]);
    assert!(last["next_cursor"].is_null());

    // A cursor is a position, so removing the boundary post doesn't break pagination.
    let archived_post = format!(
        "/api/v1/posts/{}/archive",
        first["posts"][1]["id"].as_str().unwrap()
    );
    request(&api, "PUT", &archived_post, Some(&public), ok).await;
    assert_eq!(feed_page(&api, &next_url, &viewer).await, second);
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/feed.viewer.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(
        feed_bodies(&feed_page(&api, &next_url, &viewer).await),
        ["Public older"]
    );
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/feed.private.qa",
        Some(&viewer),
        ok,
    )
    .await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follow-requests/feed.viewer.qa",
        Some(&private),
        ok,
    )
    .await;
    request(
        &api,
        "PUT",
        "/api/v1/me/blocks/feed.viewer.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(
        feed_bodies(&feed_page(&api, &next_url, &viewer).await),
        ["Public older"]
    );
    request(
        &api,
        "DELETE",
        "/api/v1/me/follows/feed.public.qa",
        Some(&viewer),
        ok,
    )
    .await;
    assert_eq!(
        feed_page(&api, &next_url, &viewer).await,
        json!({"posts":[],"next_cursor":null})
    );
}

async fn feed_page(api: &Router, uri: &str, viewer: &str) -> Value {
    post_payload(send(api, "GET", uri, Some(viewer), None).await).await
}

fn feed_bodies(page: &Value) -> Vec<&str> {
    page["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|post| post["body"].as_str().unwrap())
        .collect()
}

async fn comment_receipt(response: Response, status: StatusCode) -> String {
    assert_eq!(response.status(), status);
    post_payload(response).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn comments_preserve_thread_privacy_and_retry_safety() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let owner = account(&pool, "comment.owner.qa", "private", &hash).await;
    let reader = account(&pool, "comment.reader.qa", "public", &hash).await;
    let peer = account(&pool, "comment.peer.qa", "public", &hash).await;
    let ok = StatusCode::NO_CONTENT;
    let missing = StatusCode::NOT_FOUND;
    let post_id = comment_receipt(
        send(&api, "POST", "/api/v1/posts", Some(&owner),
            Some(json!({"client_request_id":"11111111-1111-4111-8111-000000000201","body":"A thread"}))).await,
        StatusCode::CREATED,
    ).await;
    let post_path = format!("/api/v1/posts/{post_id}");
    let route = format!("{post_path}/comments");
    let root_key = "11111111-1111-4111-8111-000000000202";
    let draft = json!({"client_request_id":root_key,"body":"  Original root  "});
    request(&api, "GET", &route, None, StatusCode::UNAUTHORIZED).await;
    request(&api, "GET", &route, Some(&reader), missing).await;
    assert_eq!(
        send(&api, "POST", &route, Some(&reader), Some(draft.clone()))
            .await
            .status(),
        missing
    );
    for (token, username) in [(&reader, "comment.reader.qa"), (&peer, "comment.peer.qa")] {
        request(
            &api,
            "PUT",
            "/api/v1/me/follows/comment.owner.qa",
            Some(token),
            ok,
        )
        .await;
        request(
            &api,
            "PUT",
            &format!("/api/v1/me/follow-requests/{username}"),
            Some(&owner),
            ok,
        )
        .await;
    }
    let (first, retry) = tokio::join!(
        send(&api, "POST", &route, Some(&reader), Some(draft.clone())),
        send(&api, "POST", &route, Some(&reader), Some(draft.clone()))
    );
    let mut statuses = [first.status(), retry.status()];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CREATED]);
    let root = post_payload(first).await["id"].as_str().unwrap().to_owned();
    assert_eq!(post_payload(retry).await["id"], root);
    let changed_draft = json!({"client_request_id":root_key,"body":"Changed retry"});
    assert_eq!(
        comment_receipt(
            send(&api, "POST", &route, Some(&reader), Some(changed_draft)).await,
            StatusCode::OK
        )
        .await,
        root
    );
    assert_eq!(
        feed_page(&api, &route, &owner).await["comments"][0]["body"],
        "Original root"
    );
    let other_root = comment_receipt(
        send(&api, "POST", &route, Some(&peer), Some(draft.clone())).await,
        StatusCode::CREATED,
    )
    .await;
    assert_ne!(root, other_root);
    sqlx::query(
        "UPDATE post_comments SET created_at = TIMESTAMPTZ '2026-01-01' WHERE post_id = $1::uuid",
    )
    .bind(&post_id)
    .execute(&pool)
    .await
    .unwrap();
    let page = feed_page(&api, &format!("{route}?limit=1"), &owner).await;
    let cursor = page["next_cursor"].as_str().unwrap();
    let second = feed_page(&api, &format!("{route}?limit=1&cursor={cursor}"), &owner).await;
    let mut ids = [root.as_str(), other_root.as_str()];
    ids.sort();
    assert_eq!(page["comments"][0]["id"], ids[0]);
    assert_eq!(second["comments"][0]["id"], ids[1]);
    assert!(second["next_cursor"].is_null());
    let edit_route = format!("{route}/{root}");
    request(
        &api,
        "GET",
        &format!("{route}?limit=51"),
        Some(&owner),
        StatusCode::BAD_REQUEST,
    )
    .await;
    let other_post = comment_receipt(
        send(&api, "POST", "/api/v1/posts", Some(&owner),
            Some(json!({"client_request_id":"11111111-1111-4111-8111-000000000203","body":"Another thread"}))).await,
        StatusCode::CREATED,
    ).await;
    assert_eq!(
        send(
            &api,
            "POST",
            &format!("/api/v1/posts/{other_post}/comments"),
            Some(&owner),
            Some(json!({"client_request_id":root_key,"parent_id":root,"body":"Wrong post"}))
        )
        .await
        .status(),
        missing
    );
    let edit = json!({"body":"Edited root"});
    assert_eq!(
        send(&api, "PATCH", &edit_route, Some(&owner), Some(edit.clone()))
            .await
            .status(),
        missing
    );
    request(&api, "DELETE", &edit_route, Some(&peer), missing).await;
    assert_eq!(
        send(&api, "PATCH", &edit_route, Some(&reader), Some(edit))
            .await
            .status(),
        ok
    );

    let mut parent = root.clone();
    let mut nested = Vec::new();
    for level in 1..=8 {
        let payload = json!({
            "client_request_id":format!("11111111-1111-4111-8111-{level:012}"),
            "parent_id":parent, "body":format!("Reply {level}")
        });
        let response = send(&api, "POST", &route, Some(&peer), Some(payload)).await;
        if level == 8 {
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            break;
        }
        let id = comment_receipt(response, StatusCode::CREATED).await;
        let replies = feed_page(&api, &format!("{route}?parent_id={parent}"), &owner).await;
        assert_eq!(replies["comments"][0]["depth"], level);
        assert_eq!(replies["comments"][0]["id"], id);
        parent = id.clone();
        nested.push(id);
    }
    let first_reply = &nested[0];
    request(
        &api,
        "PUT",
        "/api/v1/me/blocks/comment.reader.qa",
        Some(&peer),
        ok,
    )
    .await;
    request(
        &api,
        "GET",
        &format!("{route}?parent_id={first_reply}"),
        Some(&peer),
        missing,
    )
    .await;
    request(
        &api,
        "DELETE",
        "/api/v1/me/blocks/comment.reader.qa",
        Some(&peer),
        ok,
    )
    .await;
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/comment.reader.qa",
        Some(&owner),
        ok,
    )
    .await;
    request(
        &api,
        "GET",
        &format!("{route}?parent_id={first_reply}"),
        Some(&peer),
        missing,
    )
    .await;
    request(&api, "DELETE", &edit_route, Some(&reader), ok).await;
    request(&api, "DELETE", &edit_route, Some(&reader), ok).await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/comment.owner.qa",
        Some(&reader),
        ok,
    )
    .await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follow-requests/comment.reader.qa",
        Some(&owner),
        ok,
    )
    .await;
    assert_eq!(
        send(&api, "POST", &route, Some(&reader), Some(draft))
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let roots = feed_page(&api, &route, &owner).await;
    let roots = roots["comments"].as_array().unwrap();
    let removed = roots.iter().find(|row| row["id"] == root).unwrap();
    assert_eq!(removed["deleted"], true);
    assert!(removed["body"].is_null() && removed["author_username"].is_null());
    assert_eq!(
        feed_page(&api, &format!("{route}?parent_id={root}"), &owner).await["comments"][0]["id"],
        *first_reply
    );

    let archive = format!("{post_path}/archive");
    request(&api, "PUT", &archive, Some(&owner), ok).await;
    request(&api, "GET", &route, Some(&owner), missing).await;
    request(&api, "DELETE", &archive, Some(&owner), ok).await;
    sqlx::query("DELETE FROM app_users WHERE email_normalized = 'comment.peer.qa@example.test'")
        .execute(&pool)
        .await
        .unwrap();
    let replies = feed_page(&api, &format!("{route}?parent_id={root}"), &owner).await;
    assert_eq!(replies["comments"][0]["id"], *first_reply);
    assert!(replies["comments"][0]["body"].is_null());
    request(&api, "DELETE", &post_path, Some(&owner), ok).await;
    request(&api, "GET", &route, Some(&owner), missing).await;
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM post_comments WHERE post_id = $1::uuid")
            .bind(&post_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, 0);
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn reactions_are_idempotent_and_follow_current_post_access() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let author = account(&pool, "react.author.qa", "private", &hash).await;
    let reader = account(&pool, "react.reader.qa", "public", &hash).await;
    let peer = account(&pool, "react.peer.qa", "public", &hash).await;
    let ok = StatusCode::NO_CONTENT;
    let missing = StatusCode::NOT_FOUND;
    let created = send(
        &api,
        "POST",
        "/api/v1/posts",
        Some(&author),
        Some(json!({"client_request_id":"11111111-1111-4111-8111-000000000100","body":"A private post with reactions"})),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let post = post_payload(created).await;
    let id = post["id"].as_str().unwrap();
    let post_path = format!("/api/v1/posts/{id}");
    let route = format!("{post_path}/reactions");
    let archive = format!("{post_path}/archive");
    let react = |token, kind| send(&api, "PUT", &route, Some(token), Some(json!({"kind":kind})));
    for method in ["GET", "DELETE"] {
        request(&api, method, &route, None, StatusCode::UNAUTHORIZED).await;
    }
    assert_eq!(
        send(&api, "PUT", &route, None, Some(json!({"kind":"like"})))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        react(&reader, "unsupported").await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(react(&reader, "like").await.status(), missing);
    request(&api, "GET", &route, Some(&reader), missing).await;
    request(
        &api,
        "DELETE",
        "/api/v1/posts/11111111-1111-4111-8111-000000000199/reactions",
        Some(&reader),
        ok,
    )
    .await;
    assert_eq!(
        feed_page(&api, &route, &author).await,
        json!({"viewer_reaction":null,"like_count":0,"love_count":0,"laugh_count":0,"celebrate_count":0})
    );

    for (actor, username) in [(&reader, "react.reader.qa"), (&peer, "react.peer.qa")] {
        request(
            &api,
            "PUT",
            "/api/v1/me/follows/react.author.qa",
            Some(actor),
            ok,
        )
        .await;
        request(
            &api,
            "PUT",
            &format!("/api/v1/me/follow-requests/{username}"),
            Some(&author),
            ok,
        )
        .await;
    }
    let (first, retry) = tokio::join!(react(&reader, "like"), react(&reader, "like"));
    assert_eq!(first.status(), ok);
    assert_eq!(retry.status(), ok);
    assert_eq!(feed_page(&api, &route, &reader).await["like_count"], 1);
    assert_eq!(react(&reader, "love").await.status(), ok);
    assert_eq!(react(&peer, "laugh").await.status(), ok);
    assert_eq!(
        feed_page(&api, &route, &reader).await,
        json!({"viewer_reaction":"love","like_count":0,"love_count":1,"laugh_count":1,"celebrate_count":0})
    );

    request(
        &api,
        "PUT",
        "/api/v1/me/blocks/react.peer.qa",
        Some(&reader),
        ok,
    )
    .await;
    assert_eq!(feed_page(&api, &route, &reader).await["laugh_count"], 0);
    assert_eq!(feed_page(&api, &route, &author).await["laugh_count"], 1);
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/react.reader.qa",
        Some(&author),
        ok,
    )
    .await;
    request(&api, "GET", &route, Some(&reader), missing).await;
    assert_eq!(react(&reader, "celebrate").await.status(), missing);
    assert_eq!(feed_page(&api, &route, &author).await["love_count"], 0);
    for _ in 0..2 {
        request(&api, "DELETE", &route, Some(&reader), ok).await;
    }
    assert_eq!(feed_page(&api, &route, &author).await["laugh_count"], 1);

    request(&api, "PUT", &archive, Some(&author), ok).await;
    request(&api, "GET", &route, Some(&author), missing).await;
    assert_eq!(react(&author, "celebrate").await.status(), missing);
    request(&api, "DELETE", &archive, Some(&author), ok).await;
    assert_eq!(feed_page(&api, &route, &author).await["laugh_count"], 1);

    // Hold the lock used by a reaction write, then let a post deletion start
    // before the reaction commits. The deletion must also clear that late row.
    let mut writing = pool.begin().await.unwrap();
    let writer_pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *writing)
        .await
        .unwrap();
    sqlx::query("SELECT id FROM posts WHERE id = $1::uuid FOR SHARE")
        .bind(id)
        .execute(&mut *writing)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO post_reactions (post_id, reactor_user_id, kind)
         SELECT $1::uuid, user_id, 'celebrate' FROM profiles WHERE username_normalized = 'react.author.qa'",
    ).bind(id).execute(&mut *writing).await.unwrap();
    let delete_options: sqlx::postgres::PgConnectOptions = database_url.parse().unwrap();
    let delete_pool = PgPool::connect_with(
        delete_options.options([("default_transaction_isolation", "repeatable read")]),
    )
    .await
    .unwrap();
    let delete_api = application(delete_pool);
    let delete_author = author.clone();
    let deleting = tokio::spawn(async move {
        request(&delete_api, "DELETE", &post_path, Some(&delete_author), ok).await;
    });
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE $1 = ANY(pg_blocking_pids(pid)))",
            ).bind(writer_pid).fetch_one(&pool).await.unwrap();
            if waiting {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }).await.unwrap();
    writing.commit().await.unwrap();
    deleting.await.unwrap();
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM post_reactions WHERE post_id = $1::uuid")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, 0);
    request(&api, "GET", &route, Some(&peer), missing).await;
    assert_eq!(react(&peer, "celebrate").await.status(), missing);
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn mute_settings_are_owner_scoped_and_recheck_discoverability() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let viewer = account(&pool, "mute.viewer.qa", "public", &hash).await;
    let private = account(&pool, "mute.private.qa", "private", &hash).await;
    let list = "/api/v1/me/mutes";
    let target = "/api/v1/me/mutes/mute.private.qa";
    let follow = "/api/v1/me/follows/mute.private.qa";
    let block = "/api/v1/me/blocks/mute.viewer.qa";
    let ok = StatusCode::NO_CONTENT;
    let empty = json!({"usernames":[],"next_after":null});

    for (method, path) in [("GET", list), ("PUT", target), ("DELETE", target)] {
        request(&api, method, path, None, StatusCode::UNAUTHORIZED).await;
    }
    for (method, path) in [
        ("GET", "/api/v1/me/mutes?after=no..username"),
        ("PUT", "/api/v1/me/mutes/no..username"),
    ] {
        request(&api, method, path, Some(&viewer), StatusCode::BAD_REQUEST).await;
    }
    request(&api, "PUT", follow, Some(&viewer), ok).await;
    for path in [
        target,
        "/api/v1/me/mutes/missing.qa",
        "/api/v1/me/mutes/mute.viewer.qa",
    ] {
        assert!(
            request(&api, "PUT", path, Some(&viewer), ok)
                .await
                .is_empty()
        );
    }
    request(
        &api,
        "PUT",
        "/api/v1/me/follow-requests/mute.viewer.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(feed_page(&api, list, &viewer).await, empty);

    tokio::join!(
        request(&api, "PUT", target, Some(&viewer), ok),
        request(&api, "PUT", target, Some(&viewer), ok)
    );
    let visible = json!({"usernames":["mute.private.qa"],"next_after":null});
    assert_eq!(feed_page(&api, list, &viewer).await, visible);
    assert_eq!(feed_page(&api, list, &private).await, empty);

    request(&api, "PUT", block, Some(&private), ok).await;
    assert_eq!(feed_page(&api, list, &viewer).await, empty);
    request(&api, "DELETE", block, Some(&private), ok).await;
    assert_eq!(feed_page(&api, list, &viewer).await, empty);
    request(&api, "PUT", follow, Some(&viewer), ok).await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follow-requests/mute.viewer.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(feed_page(&api, list, &viewer).await, visible);
    request(&api, "DELETE", follow, Some(&viewer), ok).await;
    request(&api, "DELETE", target, Some(&viewer), ok).await;
    request(&api, "DELETE", target, Some(&viewer), ok).await;

    sqlx::query(
        "WITH new_users AS (
            INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
            SELECT 'muted.' || to_char(i, 'FM00') || '@example.test', $1, 'active', now()
            FROM generate_series(1, 51) i RETURNING id, email_normalized
         ), new_profiles AS (
            INSERT INTO profiles (user_id, username_normalized, visibility)
            SELECT id, split_part(email_normalized, '@', 1), 'public' FROM new_users RETURNING user_id
         )
         INSERT INTO profile_mutes (muter_user_id, muted_user_id)
         SELECT (SELECT user_id FROM profiles WHERE username_normalized = 'mute.viewer.qa'), user_id
         FROM new_profiles",
    )
    .bind(&hash)
    .execute(&pool)
    .await
    .unwrap();
    let first = feed_page(&api, list, &viewer).await;
    assert_eq!(first["usernames"].as_array().unwrap().len(), 50);
    assert_eq!(first["next_after"], "muted.50");
    assert_eq!(
        feed_page(&api, "/api/v1/me/mutes?after=muted.50", &viewer).await,
        json!({"usernames":["muted.51"],"next_after":null})
    );
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn text_post_reads_and_writes_respect_relationships_and_lifecycle() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let author = account(&pool, "post.author.qa", "private", &hash).await;
    let reader = account(&pool, "post.reader.qa", "public", &hash).await;
    let create = "/api/v1/posts";
    let key = "11111111-1111-4111-8111-111111111111";
    let draft = json!({"client_request_id": key, "body": "  Testing private posts.  "});
    let ok = StatusCode::NO_CONTENT;
    let missing = StatusCode::NOT_FOUND;

    assert_eq!(
        send(&api, "POST", create, None, Some(draft.clone()))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    for bad in [
        json!({"client_request_id": "not-a-uuid", "body": "text"}),
        json!({"client_request_id": key, "body": " \n "}),
        json!({"client_request_id": key, "body": "🌿".repeat(2001)}),
        json!({"client_request_id": key, "body": "invalid\u{0}text"}),
    ] {
        assert_eq!(
            send(&api, "POST", create, Some(&author), Some(bad))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
    }

    let (first, retry) = tokio::join!(
        send(&api, "POST", create, Some(&author), Some(draft.clone())),
        send(&api, "POST", create, Some(&author), Some(draft.clone()))
    );
    let mut statuses = [first.status(), retry.status()];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CREATED]);
    let post = post_payload(first).await;
    assert_eq!(post_payload(retry).await["id"], post["id"]);
    assert_eq!(post["body"], "Testing private posts.");
    assert_eq!(post["author_username"], "post.author.qa");
    assert_eq!(post["archived"], false);
    let own_copy = send(&api, "POST", create, Some(&reader), Some(draft.clone())).await;
    assert_eq!(own_copy.status(), StatusCode::CREATED);
    assert_ne!(post_payload(own_copy).await["id"], post["id"]);
    let id = post["id"].as_str().unwrap();
    let path = format!("/api/v1/posts/{id}");
    let archive = format!("{path}/archive");

    request(&api, "GET", &path, Some(&author), StatusCode::OK).await;
    request(&api, "GET", &path, None, StatusCode::UNAUTHORIZED).await;
    request(&api, "GET", &path, Some(&reader), missing).await;
    assert_eq!(
        send(
            &api,
            "PATCH",
            &path,
            Some(&reader),
            Some(json!({"body": "Not mine"}))
        )
        .await
        .status(),
        missing
    );
    request(&api, "PUT", &archive, Some(&reader), missing).await;
    request(&api, "DELETE", &path, Some(&reader), missing).await;

    let follow = "/api/v1/me/follows/post.author.qa";
    let decision = "/api/v1/me/follow-requests/post.reader.qa";
    request(&api, "PUT", follow, Some(&reader), ok).await;
    request(&api, "GET", &path, Some(&reader), missing).await;
    request(&api, "PUT", decision, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&reader), StatusCode::OK).await;
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/post.reader.qa",
        Some(&author),
        ok,
    )
    .await;
    request(&api, "GET", &path, Some(&reader), missing).await;

    sqlx::query(
        "UPDATE profiles SET visibility = 'public' WHERE username_normalized = 'post.author.qa'",
    )
    .execute(&pool)
    .await
    .unwrap();
    request(&api, "GET", &path, Some(&reader), StatusCode::OK).await;
    let block_author = "/api/v1/me/blocks/post.author.qa";
    request(&api, "PUT", block_author, Some(&reader), ok).await;
    request(&api, "GET", &path, Some(&reader), missing).await;
    request(&api, "DELETE", block_author, Some(&reader), ok).await;
    let block_reader = "/api/v1/me/blocks/post.reader.qa";
    request(&api, "PUT", block_reader, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&reader), missing).await;
    request(&api, "DELETE", block_reader, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&reader), StatusCode::OK).await;

    let revised = "🌿".repeat(2000);
    assert_eq!(
        send(
            &api,
            "PATCH",
            &path,
            Some(&author),
            Some(json!({"body": revised}))
        )
        .await
        .status(),
        ok
    );
    let replay = send(&api, "POST", create, Some(&author), Some(draft.clone())).await;
    assert_eq!(replay.status(), StatusCode::OK);
    assert_eq!(post_payload(replay).await["body"], revised);

    request(&api, "PUT", &archive, Some(&author), ok).await;
    request(&api, "PUT", &archive, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&reader), missing).await;
    assert_eq!(
        post_payload(send(&api, "GET", &path, Some(&author), None).await).await["archived"],
        true
    );
    assert_eq!(
        send(
            &api,
            "PATCH",
            &path,
            Some(&author),
            Some(json!({"body":"Archived edit"}))
        )
        .await
        .status(),
        missing
    );
    request(&api, "DELETE", &archive, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&reader), StatusCode::OK).await;

    request(&api, "DELETE", &path, Some(&author), ok).await;
    request(&api, "DELETE", &path, Some(&author), ok).await;
    request(&api, "GET", &path, Some(&author), missing).await;
    assert_eq!(
        send(&api, "POST", create, Some(&author), Some(draft))
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let body: String = sqlx::query_scalar("SELECT body FROM posts WHERE id = $1::uuid")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(body.is_empty());

    let no_profile = account(&pool, "post.orphan.qa", "private", &hash).await;
    sqlx::query("DELETE FROM profiles WHERE username_normalized = 'post.orphan.qa'")
        .execute(&pool)
        .await
        .unwrap();
    let orphan_draft = json!({"client_request_id": key, "body": "Must roll back"});
    assert_eq!(
        send(&api, "POST", create, Some(&no_profile), Some(orphan_draft))
            .await
            .status(),
        StatusCode::CONFLICT
    );
    let orphan_posts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM posts JOIN app_users ON app_users.id = posts.author_user_id
         WHERE email_normalized = 'post.orphan.qa@example.test'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(orphan_posts, 0);
}

#[tokio::test]
#[ignore = "requires a dedicated disposable PostgreSQL database; run explicitly with --ignored"]
async fn follow_requests_preserve_ownership_privacy_and_blocks() {
    let database_url = std::env::var("DATABASE_URL").expect("use a disposable PostgreSQL database");
    let pool = database::connect_and_migrate(&database_url).await.unwrap();
    let api = application(pool.clone());
    let hash = identity::hash_password(TEST_PASSWORD).unwrap();
    let private = account(&pool, "private.qa", "private", &hash).await;
    let public = account(&pool, "public.qa", "public", &hash).await;
    let stranger = account(&pool, "stranger.qa", "private", &hash).await;
    let ok = StatusCode::NO_CONTENT;
    let follow_private = "/api/v1/me/follows/private.qa";
    let follow_public = "/api/v1/me/follows/public.qa";
    let pending = "/api/v1/me/follow-requests";
    let decide_public = "/api/v1/me/follow-requests/public.qa";

    request(&api, "PUT", follow_private, None, StatusCode::UNAUTHORIZED).await;
    request(&api, "GET", pending, None, StatusCode::UNAUTHORIZED).await;
    request(
        &api,
        "PUT",
        "/api/v1/me/follows/bad..name",
        Some(&public),
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert!(
        request(
            &api,
            "PUT",
            "/api/v1/me/follows/missing.qa",
            Some(&public),
            ok
        )
        .await
        .is_empty()
    );
    assert!(
        request(&api, "PUT", follow_public, Some(&public), ok)
            .await
            .is_empty()
    );
    assert_eq!(follows(&pool, "public.qa", "public.qa").await, None);

    let public_profile = "/api/v1/profiles/public.qa";
    let own = request(&api, "GET", public_profile, Some(&public), StatusCode::OK).await;
    let own: Value = serde_json::from_slice(&own).unwrap();
    assert_eq!(own["is_self"], true);
    assert!(own["follow_accepted"].is_null());

    request(&api, "PUT", follow_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, Some(true));
    let followed = request(&api, "GET", public_profile, Some(&private), StatusCode::OK).await;
    let followed: Value = serde_json::from_slice(&followed).unwrap();
    assert_eq!(followed["is_self"], false);
    assert_eq!(followed["follow_accepted"], true);
    let unrelated = request(&api, "GET", public_profile, Some(&stranger), StatusCode::OK).await;
    let unrelated: Value = serde_json::from_slice(&unrelated).unwrap();
    assert!(unrelated["follow_accepted"].is_null());

    tokio::join!(
        request(&api, "PUT", follow_private, Some(&public), ok),
        request(&api, "PUT", follow_private, Some(&public), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(false));
    let owner_page = request(&api, "GET", pending, Some(&private), StatusCode::OK).await;
    assert_eq!(
        serde_json::from_slice::<Value>(&owner_page).unwrap(),
        json!({"usernames":["public.qa"],"next_after":null})
    );
    let stranger_page = request(&api, "GET", pending, Some(&stranger), StatusCode::OK).await;
    assert_eq!(
        serde_json::from_slice::<Value>(&stranger_page).unwrap(),
        json!({"usernames":[],"next_after":null})
    );

    let private_profile = "/api/v1/profiles/private.qa";
    request(
        &api,
        "GET",
        private_profile,
        Some(&public),
        StatusCode::NOT_FOUND,
    )
    .await;
    sqlx::query(
        "UPDATE profiles SET visibility = 'public' WHERE username_normalized = 'private.qa'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let pending_profile =
        request(&api, "GET", private_profile, Some(&public), StatusCode::OK).await;
    let pending_profile: Value = serde_json::from_slice(&pending_profile).unwrap();
    assert_eq!(pending_profile["follow_accepted"], false);
    sqlx::query(
        "UPDATE profiles SET visibility = 'private' WHERE username_normalized = 'private.qa'",
    )
    .execute(&pool)
    .await
    .unwrap();

    request(&api, "PUT", decide_public, Some(&stranger), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(false));
    request(&api, "DELETE", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    request(&api, "PUT", follow_private, Some(&public), ok).await;
    request(&api, "DELETE", follow_private, Some(&public), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    request(&api, "PUT", follow_private, Some(&public), ok).await;
    request(&api, "PUT", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(true));
    request(&api, "DELETE", decide_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, Some(true));
    request(
        &api,
        "DELETE",
        "/api/v1/me/followers/public.qa",
        Some(&private),
        ok,
    )
    .await;
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);

    let block = "/api/v1/me/blocks/public.qa";
    tokio::join!(
        request(&api, "PUT", follow_private, Some(&public), ok),
        request(&api, "PUT", block, Some(&private), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);
    request(
        &api,
        "GET",
        public_profile,
        Some(&private),
        StatusCode::NOT_FOUND,
    )
    .await;
    request(&api, "PUT", follow_public, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);
    request(&api, "DELETE", block, Some(&private), ok).await;
    assert_eq!(follows(&pool, "private.qa", "public.qa").await, None);

    request(&api, "PUT", follow_private, Some(&public), ok).await;
    tokio::join!(
        request(&api, "PUT", decide_public, Some(&private), ok),
        request(&api, "PUT", block, Some(&private), ok)
    );
    assert_eq!(follows(&pool, "public.qa", "private.qa").await, None);

    request(
        &api,
        "GET",
        "/api/v1/me/follow-requests?after=bad..name",
        Some(&private),
        StatusCode::BAD_REQUEST,
    )
    .await;
    sqlx::query(
        "WITH new_users AS (
           INSERT INTO app_users (email_normalized, password_hash, account_status, email_verified_at)
           SELECT 'follower.' || to_char(i,'FM00') || '@example.test', $1, 'active', now()
           FROM generate_series(1, 51) i RETURNING id, email_normalized
         ), new_profiles AS (
           INSERT INTO profiles (user_id, username_normalized)
           SELECT id, split_part(email_normalized, '@', 1) FROM new_users RETURNING user_id
         )
         INSERT INTO profile_follows (follower_user_id, followed_user_id)
         SELECT user_id, (SELECT user_id FROM profiles WHERE username_normalized = 'private.qa')
         FROM new_profiles",
    )
    .bind(&hash)
    .execute(&pool)
    .await
    .unwrap();
    let first = request(&api, "GET", pending, Some(&private), StatusCode::OK).await;
    let first: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(first["usernames"].as_array().unwrap().len(), 50);
    assert_eq!(first["next_after"], "follower.50");
    let last = request(
        &api,
        "GET",
        "/api/v1/me/follow-requests?after=follower.50",
        Some(&private),
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&last).unwrap(),
        json!({"usernames":["follower.51"],"next_after":null})
    );
}
