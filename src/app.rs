use crate::{config::Config, modules, openapi::ApiDoc};
use axum::{routing::get, Router};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
}

pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .nest(
            "/api/v1/callsigns",
            modules::callsign::routes::public_router(),
        )
        .nest("/api/v1/discovery", modules::discovery::public_router())
        .nest(
            "/api/v1/frequency",
            modules::frequency::routes::public_router(),
        )
        .nest(
            "/api/v1/satellites",
            modules::satellite::routes::public_router(),
        )
        .nest(
            "/api/v1/admin/discovery",
            modules::discovery::admin_router(),
        )
        .nest(
            "/api/v1/admin/satellites",
            modules::satellite::routes::admin_router(),
        )
        .with_state(state);

    api.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest_service("/admin", ServeDir::new("admin/dist"))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

async fn health() -> &'static str {
    "ok"
}
