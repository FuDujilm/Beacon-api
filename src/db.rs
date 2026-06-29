use sqlx::{postgres::PgPoolOptions, PgPool};

pub async fn connect_pool(database_url: &str) -> anyhow::Result<PgPool> {
    Ok(PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?)
}

pub async fn prepare_database(pool: &PgPool) -> anyhow::Result<()> {
    if table_exists(pool, "users").await? {
        ensure_qso_management_schema(pool).await?;
        return Ok(());
    }

    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

async fn table_exists(pool: &PgPool, table_name: &str) -> anyhow::Result<bool> {
    let exists = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
            SELECT 1
            FROM information_schema.tables
            WHERE table_schema = 'public' AND table_name = $1
        )
        "#,
    )
    .bind(table_name)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

async fn ensure_qso_management_schema(pool: &PgPool) -> anyhow::Result<()> {
    let statements = [
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS station_callsign TEXT",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS rst_sent TEXT",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS rst_received TEXT",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS sat_name TEXT",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS prop_mode TEXT",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS qso_confirm_status TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS qsl_status TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS lotw_status TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS cloudlog_status TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS clublog_status TEXT NOT NULL DEFAULT 'none'",
        "ALTER TABLE qso_logs ADD COLUMN IF NOT EXISTS qrz_status TEXT NOT NULL DEFAULT 'none'",
        r#"
        CREATE TABLE IF NOT EXISTS qsl_static_links (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            token TEXT NOT NULL UNIQUE,
            expires_at TIMESTAMPTZ,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            used_at TIMESTAMPTZ
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_qsl_static_links_token ON qsl_static_links(token)",
        "CREATE INDEX IF NOT EXISTS idx_qsl_static_links_user_qso ON qsl_static_links(user_id, qso_id)",
        r#"
        CREATE TABLE IF NOT EXISTS qsl_dynamic_links (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            token TEXT NOT NULL UNIQUE,
            verifier_code_hash TEXT,
            verifier_code_expires_at TIMESTAMPTZ,
            verifier_required BOOLEAN NOT NULL DEFAULT FALSE,
            is_active BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            UNIQUE(user_id)
        )
        "#,
        "ALTER TABLE qsl_dynamic_links ADD COLUMN IF NOT EXISTS verifier_code_expires_at TIMESTAMPTZ",
        "CREATE INDEX IF NOT EXISTS idx_qsl_dynamic_links_token ON qsl_dynamic_links(token)",
        r#"
        CREATE TABLE IF NOT EXISTS qsl_receipts (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
            link_type TEXT NOT NULL CHECK (link_type IN ('static', 'dynamic')),
            link_token TEXT NOT NULL,
            verifier_used BOOLEAN NOT NULL DEFAULT FALSE,
            confirmer_callsign TEXT,
            note TEXT,
            received_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )
        "#,
        "ALTER TABLE qsl_receipts DROP CONSTRAINT IF EXISTS qsl_receipts_link_type_check",
        "ALTER TABLE qsl_receipts ADD CONSTRAINT qsl_receipts_link_type_check CHECK (link_type IN ('static', 'dynamic', 'manual'))",
        "CREATE INDEX IF NOT EXISTS idx_qsl_receipts_user_qso ON qsl_receipts(user_id, qso_id)",
        r#"
        CREATE TABLE IF NOT EXISTS qso_confirmations (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
            source TEXT NOT NULL DEFAULT 'manual',
            confirmer_callsign TEXT,
            note TEXT,
            confirmed_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_qso_confirmations_user_qso ON qso_confirmations(user_id, qso_id)",
        r#"
        CREATE TABLE IF NOT EXISTS qso_confirmation_requests (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            requester_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            requester_qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
            target_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            target_qso_id UUID REFERENCES qso_logs(id) ON DELETE SET NULL,
            station_callsign TEXT NOT NULL,
            counterparty_callsign TEXT NOT NULL,
            band TEXT NOT NULL,
            mode TEXT NOT NULL,
            frequency TEXT NOT NULL,
            qso_time TIMESTAMPTZ NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            confirmed_at TIMESTAMPTZ,
            UNIQUE(requester_user_id, requester_qso_id, target_user_id)
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_qso_confirmation_requests_target ON qso_confirmation_requests(target_user_id, status, created_at DESC)",
        r#"
        CREATE TABLE IF NOT EXISTS qso_confirmation_links (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            qso_id UUID NOT NULL REFERENCES qso_logs(id) ON DELETE CASCADE,
            token TEXT NOT NULL UNIQUE,
            expires_at TIMESTAMPTZ,
            confirmer_callsign TEXT,
            note TEXT,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            used_at TIMESTAMPTZ
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_qso_confirmation_links_token ON qso_confirmation_links(token)",
        "CREATE INDEX IF NOT EXISTS idx_qso_confirmation_links_user_qso ON qso_confirmation_links(user_id, qso_id)",
        r#"
        CREATE TABLE IF NOT EXISTS user_notifications (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            type TEXT NOT NULL,
            title TEXT NOT NULL,
            body TEXT,
            resource_type TEXT,
            resource_id UUID,
            read_at TIMESTAMPTZ,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_user_notifications_user_created ON user_notifications(user_id, created_at DESC)",
        r#"
        CREATE TABLE IF NOT EXISTS qso_sync_runs (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            platform TEXT NOT NULL,
            direction TEXT NOT NULL,
            status TEXT NOT NULL,
            qso_count INTEGER NOT NULL DEFAULT 0,
            success_count INTEGER NOT NULL DEFAULT 0,
            error_count INTEGER NOT NULL DEFAULT 0,
            error TEXT,
            started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
            finished_at TIMESTAMPTZ
        )
        "#,
        "CREATE INDEX IF NOT EXISTS idx_qso_sync_runs_user_started ON qso_sync_runs(user_id, started_at DESC)",
    ];

    for statement in statements {
        sqlx::query(statement).execute(pool).await?;
    }
    Ok(())
}
