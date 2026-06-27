UPDATE discovery_exam_sources
SET
    parser_key = 'sichuan_exam_api',
    parser_config = jsonb_build_object(
        'method', 'GET',
        'no_proxy', true,
        'headers', jsonb_build_object(
            'User-Agent', 'okhttp/3.3.0'
        )
    ),
    updated_at = now()
WHERE url = 'http://171.221.174.122:8090/cus?getExamProjects&cerId=';
