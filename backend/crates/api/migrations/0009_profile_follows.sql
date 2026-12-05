CREATE TABLE profile_follows (
    follower_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    followed_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    requested_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    accepted_at TIMESTAMPTZ,
    PRIMARY KEY (follower_user_id, followed_user_id),
    CHECK (follower_user_id <> followed_user_id)
);

CREATE INDEX profile_follows_incoming_idx ON profile_follows (followed_user_id, follower_user_id);
