UPDATE discovery_exam_sources
SET content_type = 'exam_info',
    updated_at = now()
WHERE content_type = 'exam_notice';

UPDATE discovery_exam_events
SET content_type = 'exam_info',
    dedup_key = regexp_replace(dedup_key, '^([^|]+)\|exam_notice\|', '\1|exam_info|'),
    tags = array_replace(tags, '考试安排', '考试资讯'),
    updated_at = now()
WHERE content_type = 'exam_notice';
