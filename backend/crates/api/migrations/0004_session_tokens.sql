ALTER TABLE auth_sessions
    ADD COLUMN access_token_hash BYTEA UNIQUE,
    ADD COLUMN access_expires_at TIMESTAMPTZ;

UPDATE auth_sessions
SET revoked_at = COALESCE(revoked_at, now())
WHERE access_token_hash IS NULL OR access_expires_at IS NULL;

ALTER TABLE auth_sessions
    ADD CONSTRAINT auth_sessions_access_hash_length
        CHECK (access_token_hash IS NULL OR octet_length(access_token_hash) = 32),
    ADD CONSTRAINT auth_sessions_access_expiry_after_creation
        CHECK (access_expires_at IS NULL OR access_expires_at > created_at);

CREATE INDEX auth_sessions_access_active_idx
    ON auth_sessions (access_token_hash, access_expires_at)
    WHERE revoked_at IS NULL AND access_token_hash IS NOT NULL;

ALTER TABLE identity_rate_limits DROP CONSTRAINT identity_rate_limits_scope_check;
ALTER TABLE identity_rate_limits ADD CONSTRAINT identity_rate_limits_scope_check
    CHECK (scope IN ('register', 'verify_email', 'resend_email', 'login', 'refresh'));
