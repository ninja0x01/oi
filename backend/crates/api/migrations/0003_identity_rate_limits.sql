CREATE TABLE identity_rate_limits (
    scope TEXT NOT NULL CHECK (scope IN ('register', 'verify_email', 'resend_email')),
    subject_digest BYTEA NOT NULL CHECK (octet_length(subject_digest) = 32),
    window_started_at TIMESTAMPTZ NOT NULL,
    request_count INTEGER NOT NULL CHECK (request_count > 0),
    PRIMARY KEY (scope, subject_digest)
);

CREATE INDEX identity_rate_limits_window_idx ON identity_rate_limits (window_started_at);
