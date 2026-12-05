CREATE TABLE posts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    author_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    client_request_id UUID NOT NULL,
    body TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    archived_at TIMESTAMPTZ,
    deleted_at TIMESTAMPTZ,
    UNIQUE (author_user_id, client_request_id),
    CHECK (
        (deleted_at IS NULL AND char_length(body) BETWEEN 1 AND 2000)
        OR (deleted_at IS NOT NULL AND body = '')
    )
);

CREATE INDEX posts_active_author_timeline_idx
    ON posts (author_user_id, created_at DESC, id DESC)
    WHERE archived_at IS NULL AND deleted_at IS NULL;
