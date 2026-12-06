CREATE TABLE post_reactions (
    post_id UUID NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    reactor_user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('like', 'love', 'laugh', 'celebrate')),
    PRIMARY KEY (post_id, reactor_user_id)
);

CREATE INDEX post_reactions_reactor_idx ON post_reactions (reactor_user_id);
