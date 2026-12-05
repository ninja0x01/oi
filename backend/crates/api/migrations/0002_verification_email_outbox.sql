CREATE TABLE verification_email_outbox (
    challenge_id UUID PRIMARY KEY REFERENCES verification_challenges(id) ON DELETE CASCADE,
    nonce BYTEA NOT NULL CHECK (octet_length(nonce) = 24),
    encrypted_code BYTEA,
    attempts SMALLINT NOT NULL DEFAULT 0 CHECK (attempts BETWEEN 0 AND 8),
    available_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    claimed_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,
    dead_at TIMESTAMPTZ,
    last_failure_code TEXT CHECK (
        last_failure_code IS NULL OR last_failure_code IN ('smtp_failed', 'decrypt_failed', 'challenge_replaced')
    ),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (
        (delivered_at IS NULL AND dead_at IS NULL AND encrypted_code IS NOT NULL)
        OR ((delivered_at IS NOT NULL OR dead_at IS NOT NULL) AND encrypted_code IS NULL)
    )
);

CREATE INDEX verification_email_outbox_pending_idx
    ON verification_email_outbox (available_at, created_at)
    WHERE delivered_at IS NULL AND dead_at IS NULL;
