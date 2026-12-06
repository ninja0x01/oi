CREATE TABLE post_comments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    post_id UUID NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    parent_id UUID,
    depth SMALLINT NOT NULL,
    author_user_id UUID REFERENCES app_users(id) ON DELETE SET NULL,
    client_request_id UUID NOT NULL,
    body TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ,
    UNIQUE (post_id, id),
    UNIQUE (post_id, author_user_id, client_request_id),
    FOREIGN KEY (post_id, parent_id) REFERENCES post_comments (post_id, id),
    CHECK (parent_id IS DISTINCT FROM id),
    CHECK ((parent_id IS NULL AND depth = 0) OR (parent_id IS NOT NULL AND depth BETWEEN 1 AND 7)),
    CHECK (
        (deleted_at IS NULL AND author_user_id IS NOT NULL AND char_length(body) BETWEEN 1 AND 2000)
        OR (deleted_at IS NOT NULL AND body = '')
    )
);

CREATE INDEX post_comments_thread_idx ON post_comments (post_id, parent_id, created_at, id);
CREATE INDEX post_comments_author_idx ON post_comments (author_user_id);

CREATE FUNCTION redact_comment_for_removed_author() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    NEW.body := '';
    NEW.deleted_at := COALESCE(NEW.deleted_at, now());
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;

CREATE TRIGGER redact_comment_for_removed_author
BEFORE UPDATE OF author_user_id ON post_comments
FOR EACH ROW WHEN (OLD.author_user_id IS NOT NULL AND NEW.author_user_id IS NULL)
EXECUTE FUNCTION redact_comment_for_removed_author();
