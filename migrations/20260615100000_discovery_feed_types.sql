ALTER TABLE discovery_exam_sources
    ADD COLUMN content_type TEXT NOT NULL DEFAULT 'exam_notice'
    CHECK (content_type IN ('exam_notice', 'exam_info', 'license_renewal', 'policy', 'activity', 'other')),
    ADD COLUMN parser_key TEXT NOT NULL DEFAULT 'llm_generic',
    ADD COLUMN parser_config JSONB NOT NULL DEFAULT '{}'::jsonb;

ALTER TABLE discovery_exam_events
    ADD COLUMN content_type TEXT NOT NULL DEFAULT 'exam_notice'
    CHECK (content_type IN ('exam_notice', 'exam_info', 'license_renewal', 'policy', 'activity', 'other')),
    ADD COLUMN tags TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[];

CREATE INDEX idx_discovery_exam_events_feed
    ON discovery_exam_events(content_type, review_status, province, city, published_at DESC, fetched_at DESC);

UPDATE discovery_exam_sources
SET
    content_type = 'exam_notice',
    parser_key = 'sichuan_exam_api',
    parser_config = jsonb_build_object(
        'method', 'GET',
        'no_proxy', true,
        'headers', jsonb_build_object(
            'User-Agent', 'okhttp/3.3.0'
        )
    )
WHERE url = 'http://171.221.174.122:8090/cus?getExamProjects&cerId=';

UPDATE discovery_exam_sources
SET
    content_type = 'exam_notice',
    parser_key = 'crac_zhipu_exam_list_api',
    parser_config = jsonb_build_object(
        'method', 'POST',
        'headers', jsonb_build_object(
            'Content-Type', 'application/json; chartset=UTF-8',
            'Origin', 'https://zhipu.allspectrum.cn:9528',
            'Referer', 'https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/stu_choose.html',
            'X-Requested-With', 'XMLHttpRequest'
        ),
        'body', jsonb_build_object(
            'req', jsonb_build_object(
                'province', '',
                'startDate', '',
                'endDate', '',
                'page_no', 1,
                'page_size', 10,
                'type', ''
            ),
            'req_meta', jsonb_build_object(
                'user_id', '0213b3b01b004cbe85cac424644688e2'
            )
        )
    )
WHERE url = 'https://zhipu.allspectrum.cn:9528/CRAC/app/exam_exam/getExamList';

INSERT INTO discovery_exam_sources (
    name,
    url,
    source_type,
    content_type,
    parser_key,
    parser_config,
    organization,
    refresh_interval_minutes
)
VALUES (
    'CRAC 智谱考试资讯接口',
    'https://zhipu.allspectrum.cn:9528/CRAC/app/exam_advice/examAdviceList',
    'api',
    'exam_info',
    'crac_zhipu_exam_advice_api',
    jsonb_build_object(
        'method', 'POST',
        'headers', jsonb_build_object(
            'Content-Type', 'application/json; chartset=UTF-8',
            'Origin', 'https://zhipu.allspectrum.cn:9528',
            'Referer', 'https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/list_examMsg.html',
            'X-Requested-With', 'XMLHttpRequest'
        ),
        'body', jsonb_build_object(
            'req', jsonb_build_object(
                'type', '0',
                'page_no', '1',
                'page_size', '10'
            )
        ),
        'detail_url_template', 'https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/list_detail.html?id={id}&type={type}',
        'requires_cookie', false
    ),
    '中国无线电协会业余无线电分会',
    360
)
ON CONFLICT (url) DO UPDATE
SET
    name = EXCLUDED.name,
    source_type = EXCLUDED.source_type,
    content_type = EXCLUDED.content_type,
    parser_key = EXCLUDED.parser_key,
    parser_config = EXCLUDED.parser_config,
    organization = EXCLUDED.organization,
    refresh_interval_minutes = EXCLUDED.refresh_interval_minutes,
    updated_at = now();
