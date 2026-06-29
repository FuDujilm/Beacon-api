ALTER TABLE qso_logs
    ADD COLUMN IF NOT EXISTS qso_confirm_status TEXT NOT NULL DEFAULT 'none';

CREATE TABLE IF NOT EXISTS qso_confirmations (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
    source TEXT NOT NULL DEFAULT 'manual',
    confirmer_callsign TEXT,
    note TEXT,
    confirmed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_qso_confirmations_user_qso
    ON qso_confirmations(user_id, qso_id);
