INSERT INTO discovery_exam_sources (
    name,
    url,
    source_type,
    content_type,
    parser_key,
    parser_config,
    province,
    city,
    organization,
    refresh_interval_minutes
)
VALUES (
    '重庆市业余无线电通知公告',
    'https://wxdks.jjxxw.cq.gov.cn:8001/wxdks/tzgg/list.html',
    'html',
    'exam_info',
    'chongqing_notice_table_data_llm',
    jsonb_build_object(
        'method', 'GET',
        'headers', jsonb_build_object(
            'User-Agent', 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36'
        ),
        'requires_llm', true,
        'llm_max_items', 10,
        'max_bytes', 5242880
    ),
    '重庆市',
    '重庆市',
    '重庆市无线电管理机构',
    720
)
ON CONFLICT (url) DO UPDATE
SET
    name = EXCLUDED.name,
    source_type = EXCLUDED.source_type,
    content_type = EXCLUDED.content_type,
    parser_key = EXCLUDED.parser_key,
    parser_config = EXCLUDED.parser_config,
    province = EXCLUDED.province,
    city = EXCLUDED.city,
    organization = EXCLUDED.organization,
    refresh_interval_minutes = EXCLUDED.refresh_interval_minutes,
    updated_at = now();
