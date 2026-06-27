CREATE UNIQUE INDEX IF NOT EXISTS idx_discovery_exam_events_source_url_unique
    ON discovery_exam_events(source_url);
