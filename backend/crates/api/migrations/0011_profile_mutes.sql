CREATE TABLE profile_mutes (
    muter_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    muted_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    PRIMARY KEY (muter_user_id, muted_user_id),
    CHECK (muter_user_id <> muted_user_id)
);

CREATE INDEX profile_mutes_muted_user_idx ON profile_mutes (muted_user_id);
