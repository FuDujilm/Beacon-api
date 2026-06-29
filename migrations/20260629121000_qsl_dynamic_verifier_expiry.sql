ALTER TABLE qsl_dynamic_links
    ADD COLUMN IF NOT EXISTS verifier_code_expires_at TIMESTAMPTZ;
