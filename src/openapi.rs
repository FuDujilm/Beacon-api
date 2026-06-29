use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::{
    modules::callsign::models::{
        CallsignLookupResult, CallsignProfile, DxccInfo, QrzLookupRequest,
    },
    modules::discovery::models::{
        AdminEventItem, ExamSourceItem, FeedDetail, FeedItem, LlmSettingsResponse,
        ReviewEventRequest, SyncResult, TestLlmRequest, TestLlmResponse, UpdateLlmSettingsRequest,
    },
    modules::frequency::models::FrequencyAllocationItem,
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
        crate::modules::callsign::routes::lookup_callsign,
        crate::modules::callsign::routes::lookup_qrz,
        crate::modules::frequency::routes::list_allocations,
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
        CallsignProfile,
        CallsignLookupResult,
        DxccInfo,
        QrzLookupRequest,
        FrequencyAllocationItem,
        SatelliteItem,
        SatelliteDetail,
        SatelliteTransponderItem,
        SatelliteStatusSummaryItem,
        SatelliteSyncStatus,
        SatelliteSyncResult,
        ApiResponse<PageData<FeedItem>>,
        ApiResponse<PageData<FrequencyAllocationItem>>,
        ApiResponse<PageData<SatelliteItem>>,
        ApiResponse<PageData<AdminEventItem>>,
        ApiResponse<FeedDetail>,
        ApiResponse<SatelliteDetail>,
        ApiResponse<AdminEventItem>,
        ApiResponse<Vec<ExamSourceItem>>,
        ApiResponse<SyncResult>,
        ApiResponse<SatelliteSyncResult>,
        ApiResponse<CallsignLookupResult>,
        ApiResponse<Option<SatelliteSyncStatus>>,
        PageData<FeedItem>,
        PageData<FrequencyAllocationItem>,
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
