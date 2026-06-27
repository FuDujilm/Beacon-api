CREATE UNIQUE INDEX IF NOT EXISTS idx_discovery_exam_events_dedup_key
    ON discovery_exam_events(dedup_key)
    WHERE dedup_key IS NOT NULL;
