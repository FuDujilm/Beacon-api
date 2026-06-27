CREATE TABLE satellites (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    display_name TEXT NOT NULL,
    normalized_name TEXT NOT NULL UNIQUE,
    norad_cat_id INTEGER UNIQUE,
    satnogs_id TEXT,
    callsign TEXT,
    aliases TEXT[] NOT NULL DEFAULT '{}',
    status TEXT,
    countries TEXT,
    operator TEXT,
    website TEXT,
    image_url TEXT,
    launched_at TIMESTAMPTZ,
    decayed_at TIMESTAMPTZ,
    amsat_name TEXT,
    amsat_display_name TEXT,
    amsat_report_count INTEGER,
    amsat_latest_reported_at TIMESTAMPTZ,
    source_updated_at TIMESTAMPTZ,
    raw_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_satellites_name_search ON satellites USING gin (
    to_tsvector('simple', coalesce(name, '') || ' ' || coalesce(display_name, '') || ' ' || coalesce(callsign, ''))
);
CREATE INDEX idx_satellites_updated_at ON satellites(updated_at DESC);
CREATE INDEX idx_satellites_amsat_name ON satellites(amsat_name);

CREATE TABLE satellite_transponders (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    satellite_id UUID NOT NULL REFERENCES satellites(id) ON DELETE CASCADE,
    uplink TEXT,
    downlink TEXT,
    beacon TEXT,
    mode TEXT,
    callsign TEXT,
    source TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    raw_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_satellite_transponders_satellite_id ON satellite_transponders(satellite_id);
CREATE UNIQUE INDEX idx_satellite_transponders_unique ON satellite_transponders(
    satellite_id,
    source,
    coalesce(uplink, ''),
    coalesce(downlink, ''),
    coalesce(beacon, ''),
    coalesce(mode, '')
);

CREATE TABLE satellite_status_summaries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    satellite_id UUID REFERENCES satellites(id) ON DELETE SET NULL,
    amsat_name TEXT NOT NULL,
    satellite_display_name TEXT,
    report TEXT NOT NULL,
    report_count INTEGER NOT NULL DEFAULT 0,
    latest_reported_at TIMESTAMPTZ,
    raw_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (amsat_name, report)
);

CREATE INDEX idx_satellite_status_summaries_satellite_id ON satellite_status_summaries(satellite_id);
CREATE INDEX idx_satellite_status_summaries_latest ON satellite_status_summaries(latest_reported_at DESC);

CREATE TABLE satellite_sync_runs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('running', 'success', 'failed')),
    fetched_count INTEGER NOT NULL DEFAULT 0,
    inserted_count INTEGER NOT NULL DEFAULT 0,
    updated_count INTEGER NOT NULL DEFAULT 0,
    ignored_count INTEGER NOT NULL DEFAULT 0,
    error TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ
);

CREATE INDEX idx_satellite_sync_runs_started_at ON satellite_sync_runs(started_at DESC);
