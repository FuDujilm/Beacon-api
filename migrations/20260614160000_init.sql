CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    oauth_user_id TEXT NOT NULL UNIQUE,
    email TEXT,
    display_name TEXT,
    avatar_url TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE admin_roles (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('super_admin', 'admin', 'viewer')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE radio_profiles (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    callsign TEXT,
    qth TEXT,
    grid TEXT,
    license_class TEXT,
    license_expiry DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE qso_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    date_time TIMESTAMPTZ NOT NULL,
    callsign TEXT NOT NULL,
    country TEXT,
    band TEXT NOT NULL,
    mode TEXT NOT NULL,
    frequency TEXT NOT NULL,
    report TEXT,
    grid TEXT,
    notes TEXT,
    client_updated_at TIMESTAMPTZ,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_qso_logs_user_date_time ON qso_logs(user_id, date_time DESC);
CREATE INDEX idx_qso_logs_user_updated_at ON qso_logs(user_id, updated_at DESC);

CREATE TABLE frequency_bands (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    region TEXT NOT NULL DEFAULT 'CN',
    name TEXT NOT NULL,
    lower_mhz NUMERIC(12, 6) NOT NULL,
    upper_mhz NUMERIC(12, 6) NOT NULL,
    modes TEXT[] NOT NULL DEFAULT '{}',
    license_classes TEXT[] NOT NULL DEFAULT '{}',
    notes TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE common_frequencies (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    region TEXT NOT NULL DEFAULT 'CN',
    band_name TEXT NOT NULL,
    frequency_mhz NUMERIC(12, 6) NOT NULL,
    mode TEXT NOT NULL,
    label TEXT NOT NULL,
    notes TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE radio_tones (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tone_type TEXT NOT NULL CHECK (tone_type IN ('ctcss', 'dcs', 'dtcs')),
    code TEXT NOT NULL,
    frequency_hz NUMERIC(8, 2),
    polarity TEXT,
    notes TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    actor_user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    action TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id TEXT,
    ip TEXT,
    user_agent TEXT,
    details JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO frequency_bands (name, lower_mhz, upper_mhz, modes, license_classes, notes, sort_order) VALUES
('80m', 3.500000, 3.900000, ARRAY['CW','LSB','DIGI'], ARRAY['B','C'], '仅供参考，请遵守当地法规。', 10),
('40m', 7.000000, 7.200000, ARRAY['CW','LSB','DIGI'], ARRAY['A','B','C'], '仅供参考，请遵守当地法规。', 20),
('20m', 14.000000, 14.350000, ARRAY['CW','USB','DIGI'], ARRAY['B','C'], '仅供参考，请遵守当地法规。', 30),
('15m', 21.000000, 21.450000, ARRAY['CW','USB','DIGI'], ARRAY['B','C'], '仅供参考，请遵守当地法规。', 40),
('10m', 28.000000, 29.700000, ARRAY['CW','USB','FM','DIGI'], ARRAY['A','B','C'], '仅供参考，请遵守当地法规。', 50);

INSERT INTO common_frequencies (band_name, frequency_mhz, mode, label, notes, sort_order) VALUES
('40m', 7.030000, 'LSB', 'DX 窗口', '仅供参考，请遵守当地法规。', 10),
('40m', 7.074000, 'FT8', '常用数字频率', '仅供参考，请遵守当地法规。', 20),
('40m', 7.100000, 'LSB', '国内通联', '仅供参考，请遵守当地法规。', 30),
('20m', 14.074000, 'FT8', '常用数字频率', '仅供参考，请遵守当地法规。', 40),
('10m', 29.600000, 'FM', 'FM 呼叫频率', '仅供参考，请遵守当地法规。', 50);

INSERT INTO radio_tones (tone_type, code, frequency_hz, sort_order) VALUES
('ctcss', '67.0', 67.00, 10),
('ctcss', '88.5', 88.50, 20),
('ctcss', '100.0', 100.00, 30),
('ctcss', '123.0', 123.00, 40),
('dcs', '023', NULL, 100),
('dcs', '025', NULL, 110),
('dcs', '026', NULL, 120);
