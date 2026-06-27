CREATE TABLE discovery_exam_sources (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    url TEXT NOT NULL UNIQUE,
    source_type TEXT NOT NULL CHECK (source_type IN ('rss', 'html', 'wechat_official_account', 'manual')),
    province TEXT,
    city TEXT,
    organization TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    refresh_interval_minutes INTEGER NOT NULL DEFAULT 360,
    last_synced_at TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE discovery_raw_articles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_id UUID REFERENCES discovery_exam_sources(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    url TEXT NOT NULL UNIQUE,
    author TEXT,
    summary TEXT,
    raw_content TEXT,
    clean_text TEXT,
    content_hash TEXT NOT NULL UNIQUE,
    published_at TIMESTAMPTZ,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    extraction_status TEXT NOT NULL DEFAULT 'pending' CHECK (extraction_status IN ('pending', 'processing', 'extracted', 'ignored', 'failed')),
    extraction_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_discovery_raw_articles_status
    ON discovery_raw_articles(extraction_status, published_at DESC, fetched_at DESC);
CREATE INDEX idx_discovery_raw_articles_source
    ON discovery_raw_articles(source_id);

CREATE TABLE discovery_exam_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    article_id UUID REFERENCES discovery_raw_articles(id) ON DELETE SET NULL,
    source_id UUID REFERENCES discovery_exam_sources(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    province TEXT,
    city TEXT,
    exam_level TEXT,
    status TEXT NOT NULL DEFAULT 'unknown' CHECK (status IN ('draft', 'open', 'closed', 'scheduled', 'finished', 'cancelled', 'unknown')),
    review_status TEXT NOT NULL DEFAULT 'pending' CHECK (review_status IN ('pending', 'approved', 'rejected')),
    registration_start TIMESTAMPTZ,
    registration_end TIMESTAMPTZ,
    exam_time TIMESTAMPTZ,
    venue TEXT,
    signup_url TEXT,
    source_name TEXT NOT NULL,
    source_url TEXT NOT NULL,
    summary TEXT,
    llm_model TEXT,
    llm_raw_output JSONB,
    confidence REAL NOT NULL DEFAULT 0.500,
    published_at TIMESTAMPTZ,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_discovery_exam_events_public
    ON discovery_exam_events(review_status, status, published_at DESC, fetched_at DESC);
CREATE INDEX idx_discovery_exam_events_location
    ON discovery_exam_events(province, city);
CREATE INDEX idx_discovery_exam_events_source
    ON discovery_exam_events(source_id);
CREATE INDEX idx_discovery_exam_events_article
    ON discovery_exam_events(article_id);

CREATE TABLE discovery_article_extraction_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    article_id UUID REFERENCES discovery_raw_articles(id) ON DELETE SET NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ,
    success BOOLEAN NOT NULL DEFAULT FALSE,
    llm_model TEXT,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE discovery_exam_sync_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_id UUID REFERENCES discovery_exam_sources(id) ON DELETE SET NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ,
    success BOOLEAN NOT NULL DEFAULT FALSE,
    fetched_count INTEGER NOT NULL DEFAULT 0,
    inserted_count INTEGER NOT NULL DEFAULT 0,
    updated_count INTEGER NOT NULL DEFAULT 0,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO discovery_exam_sources (name, url, source_type, organization, refresh_interval_minutes)
VALUES
('CRAC 官方信息', 'https://www.crac.org.cn/', 'html', '中国无线电协会业余无线电分会', 720);
