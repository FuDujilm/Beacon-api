CREATE TABLE IF NOT EXISTS system_settings (
    key TEXT PRIMARY KEY,
    value JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO system_settings (key, value)
VALUES (
    'llm',
    jsonb_build_object(
        'api_base_url', 'https://api.openai.com/v1',
        'api_key', '',
        'model', 'gpt-4.1-mini'
    )
)
ON CONFLICT (key) DO NOTHING;
