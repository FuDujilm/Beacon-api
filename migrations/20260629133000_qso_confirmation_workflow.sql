CREATE TABLE IF NOT EXISTS qso_confirmation_requests (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    requester_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    requester_qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
    target_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    target_qso_id UUID REFERENCES qso_logs(id) ON DELETE SET NULL,
    station_callsign TEXT NOT NULL,
    counterparty_callsign TEXT NOT NULL,
    band TEXT NOT NULL,
    mode TEXT NOT NULL,
    frequency TEXT NOT NULL,
    qso_time TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'confirmed', 'failed')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    confirmed_at TIMESTAMPTZ,
    UNIQUE(requester_user_id, requester_qso_id, target_user_id)
);

CREATE INDEX IF NOT EXISTS idx_qso_confirmation_requests_target
    ON qso_confirmation_requests(target_user_id, status, created_at DESC);

CREATE TABLE IF NOT EXISTS qso_confirmation_links (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ,
    confirmer_callsign TEXT,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    used_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_qso_confirmation_links_token
    ON qso_confirmation_links(token);

CREATE INDEX IF NOT EXISTS idx_qso_confirmation_links_user_qso
    ON qso_confirmation_links(user_id, qso_id);

CREATE TABLE IF NOT EXISTS user_notifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    type TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT,
    resource_type TEXT,
    resource_id UUID,
    read_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_user_notifications_user_created
    ON user_notifications(user_id, created_at DESC);
