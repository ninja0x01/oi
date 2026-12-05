ALTER TABLE identity_rate_limits DROP CONSTRAINT identity_rate_limits_scope_check;
ALTER TABLE identity_rate_limits ADD CONSTRAINT identity_rate_limits_scope_check
    CHECK (scope IN ('register', 'verify_email', 'resend_email', 'login', 'refresh', 'password_reset'));
