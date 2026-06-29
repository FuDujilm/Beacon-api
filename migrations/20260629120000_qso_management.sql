ALTER TABLE qso_logs
    ADD COLUMN IF NOT EXISTS station_callsign TEXT,
    ADD COLUMN IF NOT EXISTS rst_sent TEXT,
    ADD COLUMN IF NOT EXISTS rst_received TEXT,
    ADD COLUMN IF NOT EXISTS sat_name TEXT,
    ADD COLUMN IF NOT EXISTS prop_mode TEXT,
    ADD COLUMN IF NOT EXISTS qsl_status TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN IF NOT EXISTS lotw_status TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN IF NOT EXISTS cloudlog_status TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN IF NOT EXISTS clublog_status TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN IF NOT EXISTS qrz_status TEXT NOT NULL DEFAULT 'none';

CREATE TABLE IF NOT EXISTS qsl_static_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    used_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_qsl_static_links_token ON qsl_static_links(token);
CREATE INDEX IF NOT EXISTS idx_qsl_static_links_user_qso ON qsl_static_links(user_id, qso_id);

CREATE TABLE IF NOT EXISTS qsl_dynamic_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    verifier_code_hash TEXT,
    verifier_code_expires_at TIMESTAMPTZ,
    verifier_required BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(user_id)
);

CREATE INDEX IF NOT EXISTS idx_qsl_dynamic_links_token ON qsl_dynamic_links(token);

CREATE TABLE IF NOT EXISTS qsl_receipts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
    link_type TEXT NOT NULL CHECK (link_type IN ('static', 'dynamic')),
    link_token TEXT NOT NULL,
    verifier_used BOOLEAN NOT NULL DEFAULT FALSE,
    confirmer_callsign TEXT,
    note TEXT,
    received_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_qsl_receipts_user_qso ON qsl_receipts(user_id, qso_id);

CREATE TABLE IF NOT EXISTS qso_sync_runs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    platform TEXT NOT NULL,
    direction TEXT NOT NULL,
    status TEXT NOT NULL,
    qso_count INTEGER NOT NULL DEFAULT 0,
    success_count INTEGER NOT NULL DEFAULT 0,
    error_count INTEGER NOT NULL DEFAULT 0,
    error TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_qso_sync_runs_user_started ON qso_sync_runs(user_id, started_at DESC);
