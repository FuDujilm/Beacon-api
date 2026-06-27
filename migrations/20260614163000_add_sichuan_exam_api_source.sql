ALTER TABLE discovery_exam_sources
    DROP CONSTRAINT discovery_exam_sources_source_type_check;

ALTER TABLE discovery_exam_sources
    ADD CONSTRAINT discovery_exam_sources_source_type_check
    CHECK (source_type IN ('rss', 'html', 'api', 'wechat_official_account', 'manual'));

INSERT INTO discovery_exam_sources (
    name,
    url,
    source_type,
    province,
    organization,
    refresh_interval_minutes
)
VALUES (
    '四川省业余无线电考试订阅源',
    'http://171.221.174.122:8090/cus?getExamProjects&cerId=',
    'api',
    '四川省',
    '四川省无线电管理机构',
    360
)
ON CONFLICT (url) DO UPDATE
SET
    name = EXCLUDED.name,
    source_type = EXCLUDED.source_type,
    province = EXCLUDED.province,
    organization = EXCLUDED.organization,
    refresh_interval_minutes = EXCLUDED.refresh_interval_minutes,
    updated_at = now();

INSERT INTO discovery_exam_sources (
    name,
    url,
    source_type,
    organization,
    refresh_interval_minutes
)
VALUES (
    'CRAC 智谱考试列表接口',
    'https://zhipu.allspectrum.cn:9528/CRAC/app/exam_exam/getExamList',
    'api',
    '中国无线电协会业余无线电分会',
    360
)
ON CONFLICT (url) DO UPDATE
SET
    name = EXCLUDED.name,
    source_type = EXCLUDED.source_type,
    organization = EXCLUDED.organization,
    refresh_interval_minutes = EXCLUDED.refresh_interval_minutes,
    updated_at = now();
