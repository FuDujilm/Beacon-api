ALTER TABLE discovery_exam_events
    ADD COLUMN external_source TEXT,
    ADD COLUMN external_id TEXT,
    ADD COLUMN dedup_key TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_discovery_exam_events_external_id
    ON discovery_exam_events(external_source, external_id)
    WHERE external_source IS NOT NULL AND external_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS idx_discovery_exam_events_dedup_key
    ON discovery_exam_events(dedup_key)
    WHERE dedup_key IS NOT NULL;
