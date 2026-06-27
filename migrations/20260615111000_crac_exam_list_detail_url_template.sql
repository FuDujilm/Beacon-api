UPDATE discovery_exam_sources
SET parser_config = parser_config
    || jsonb_build_object(
        'detail_url_template',
        'https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/list_detail.html?id={id}&type={type}'
    ),
    updated_at = now()
WHERE parser_key = 'crac_zhipu_exam_list_api';
