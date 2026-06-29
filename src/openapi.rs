use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::{
    extractors::AdminUserInfo,
    modules::admin_auth::routes::{
        AdminAuthConfigResponse, AdminTokenExchangeRequest, AdminTokenExchangeResponse,
    },
    modules::callsign::models::{
        CallsignLookupResult, CallsignProfile, DxccInfo, QrzLookupRequest,
    },
    modules::discovery::models::{
        AdminEventItem, ExamSourceItem, FeedDetail, FeedItem, LlmSettingsResponse,
        ReviewEventRequest, SyncResult, TestLlmRequest, TestLlmResponse, UpdateLlmSettingsRequest,
    },
    modules::frequency::models::FrequencyAllocationItem,
    modules::qso::models::{
        AdifImportRequest, AdifImportResult, DynamicQslLinkRequest, QslLinkResponse, QslPublicPage,
        QslPublicQsoItem, QslReceiptRequest, QslReceiptResult, QsoLogItem, QsoLogRequest,
        QsoLogUpdateRequest, QsoSyncRequest, QsoSyncResult, QuickQsoParseRequest,
        QuickQsoParseResult,
    },
    modules::satellite::models::{
        SatelliteDetail, SatelliteItem, SatelliteStatusSummaryItem, SatelliteSyncResult,
        SatelliteSyncStatus, SatelliteTransponderItem,
    },
    response::{ApiResponse, ErrorResponse, PageData},
};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::modules::discovery::routes::list_feed,
        crate::modules::discovery::routes::list_feed_updates,
        crate::modules::discovery::routes::get_feed_detail,
        crate::modules::discovery::routes::list_exams,
        crate::modules::discovery::routes::get_exam_detail,
        crate::modules::discovery::routes::list_sources,
        crate::modules::discovery::routes::list_admin_events,
        crate::modules::discovery::routes::review_event,
        crate::modules::discovery::routes::delete_event,
        crate::modules::discovery::routes::get_llm_settings,
        crate::modules::discovery::routes::update_llm_settings,
        crate::modules::discovery::routes::test_llm_settings,
        crate::modules::discovery::routes::sync_source,
        crate::modules::admin_auth::routes::get_admin_auth_config,
        crate::modules::admin_auth::routes::exchange_admin_code,
        crate::modules::admin_auth::routes::get_admin_me,
        crate::modules::callsign::routes::lookup_callsign,
        crate::modules::callsign::routes::lookup_qrz,
        crate::modules::frequency::routes::list_allocations,
        crate::modules::qso::routes::list_qso_logs,
        crate::modules::qso::routes::create_qso_log,
        crate::modules::qso::routes::update_qso_log,
        crate::modules::qso::routes::delete_qso_log,
        crate::modules::qso::routes::sync_qso_logs,
        crate::modules::qso::routes::import_adif,
        crate::modules::qso::routes::export_adif,
        crate::modules::qso::routes::quick_parse_qso,
        crate::modules::qso::routes::create_static_qsl_link,
        crate::modules::qso::routes::upsert_dynamic_qsl_link,
        crate::modules::qso::routes::get_static_qsl_page,
        crate::modules::qso::routes::get_dynamic_qsl_page,
        crate::modules::qso::routes::confirm_static_qsl,
        crate::modules::qso::routes::confirm_dynamic_qsl,
        crate::modules::satellite::routes::list_satellites,
        crate::modules::satellite::routes::list_satellite_updates,
        crate::modules::satellite::routes::get_satellite_detail,
        crate::modules::satellite::routes::get_sync_status,
        crate::modules::satellite::routes::sync_satellites
    ),
    components(schemas(
        FeedItem,
        FeedDetail,
        AdminEventItem,
        ExamSourceItem,
        LlmSettingsResponse,
        ReviewEventRequest,
        UpdateLlmSettingsRequest,
        TestLlmRequest,
        TestLlmResponse,
        SyncResult,
        AdminUserInfo,
        AdminAuthConfigResponse,
        AdminTokenExchangeRequest,
        AdminTokenExchangeResponse,
        CallsignProfile,
        CallsignLookupResult,
        DxccInfo,
        QrzLookupRequest,
        FrequencyAllocationItem,
        QsoLogItem,
        QsoLogRequest,
        QsoLogUpdateRequest,
        QsoSyncRequest,
        QsoSyncResult,
        AdifImportRequest,
        AdifImportResult,
        QuickQsoParseRequest,
        QuickQsoParseResult,
        QslLinkResponse,
        DynamicQslLinkRequest,
        QslPublicQsoItem,
        QslPublicPage,
        QslReceiptRequest,
        QslReceiptResult,
        SatelliteItem,
        SatelliteDetail,
        SatelliteTransponderItem,
        SatelliteStatusSummaryItem,
        SatelliteSyncStatus,
        SatelliteSyncResult,
        ApiResponse<PageData<FeedItem>>,
        ApiResponse<PageData<FrequencyAllocationItem>>,
        ApiResponse<PageData<QsoLogItem>>,
        ApiResponse<PageData<SatelliteItem>>,
        ApiResponse<PageData<AdminEventItem>>,
        ApiResponse<FeedDetail>,
        ApiResponse<SatelliteDetail>,
        ApiResponse<AdminEventItem>,
        ApiResponse<Vec<ExamSourceItem>>,
        ApiResponse<SyncResult>,
        ApiResponse<SatelliteSyncResult>,
        ApiResponse<AdminAuthConfigResponse>,
        ApiResponse<AdminTokenExchangeResponse>,
        ApiResponse<AdminUserInfo>,
        ApiResponse<CallsignLookupResult>,
        ApiResponse<QsoLogItem>,
        ApiResponse<QsoSyncResult>,
        ApiResponse<AdifImportResult>,
        ApiResponse<QuickQsoParseResult>,
        ApiResponse<QslLinkResponse>,
        ApiResponse<QslPublicPage>,
        ApiResponse<QslReceiptResult>,
        ApiResponse<String>,
        ApiResponse<Option<SatelliteSyncStatus>>,
        PageData<FeedItem>,
        PageData<FrequencyAllocationItem>,
        PageData<QsoLogItem>,
        PageData<SatelliteItem>,
        ErrorResponse
    )),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
