CREATE TABLE profile_blocks (
    blocker_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    blocked_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker_user_id, blocked_user_id),
    CHECK (blocker_user_id <> blocked_user_id)
);

CREATE INDEX profile_blocks_incoming_idx ON profile_blocks (blocked_user_id, blocker_user_id);
