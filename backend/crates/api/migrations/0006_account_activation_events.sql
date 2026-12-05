CREATE TABLE account_activation_events (
    user_id UUID PRIMARY KEY REFERENCES app_users(id) ON DELETE CASCADE,
    activated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE FUNCTION record_verified_account_activation()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    INSERT INTO account_activation_events (user_id)
    VALUES (NEW.id)
    ON CONFLICT (user_id) DO NOTHING;
    RETURN NEW;
END;
$$;

CREATE TRIGGER record_verified_account_activation
AFTER UPDATE OF account_status ON app_users
FOR EACH ROW
WHEN (
    OLD.account_status = 'pending_contact'
    AND NEW.account_status = 'active'
    AND NEW.email_verified_at IS NOT NULL
)
EXECUTE FUNCTION record_verified_account_activation();
