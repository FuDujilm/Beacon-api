use crate::{
    error::{ApiError, ApiResult},
    response::PageData,
};
use std::sync::OnceLock;

use super::models::{FrequencyAllocationItem, FrequencyAllocationQuery};

static CN_ALLOCATIONS: OnceLock<Vec<FrequencyAllocationItem>> = OnceLock::new();
static HK_ALLOCATIONS: OnceLock<Vec<FrequencyAllocationItem>> = OnceLock::new();
static MO_ALLOCATIONS: OnceLock<Vec<FrequencyAllocationItem>> = OnceLock::new();
static TW_ALLOCATIONS: OnceLock<Vec<FrequencyAllocationItem>> = OnceLock::new();
static ITU3_ALLOCATIONS: OnceLock<Vec<FrequencyAllocationItem>> = OnceLock::new();

pub fn list_allocations(
    query: FrequencyAllocationQuery,
) -> ApiResult<PageData<FrequencyAllocationItem>> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(80).clamp(1, 300);
    let region = query.region.unwrap_or_else(|| "CN".to_string());
    let service = normalize(query.service);
    let q = normalize(query.q);

    let mut items = allocations_for_region(&region)?.to_vec();

    items.retain(|item| {
        let service_match = match service.as_ref() {
            Some(service) => item.services.iter().any(|value| value.contains(service)),
            None => true,
        };
        let query_match = match q.as_ref() {
            Some(q) => {
                item.services.iter().any(|value| value.contains(q))
                    || item.footnotes.iter().any(|value| value.contains(q))
                    || format!("{:.6}-{:.6}", item.lower_mhz, item.upper_mhz).contains(q)
            }
            None => true,
        };
        service_match && query_match
    });
    items.sort_by_key(|item| item.sort_order);

    let total = items.len() as i64;
    let start = ((page - 1) * page_size) as usize;
    let end = (start + page_size as usize).min(items.len());
    let page_items = if start >= items.len() {
        Vec::new()
    } else {
        items[start..end].to_vec()
    };

    Ok(PageData {
        items: page_items,
        total,
        page,
        page_size,
    })
}

fn allocations_for_region(region: &str) -> ApiResult<&'static [FrequencyAllocationItem]> {
    match region.to_ascii_uppercase().as_str() {
        "CN" => load_allocations(
            &CN_ALLOCATIONS,
            "CN",
            include_str!("frequency_allocations_cn.json"),
        ),
        "HK" => load_allocations(
            &HK_ALLOCATIONS,
            "HK",
            include_str!("frequency_allocations_hk.json"),
        ),
        "MO" => load_allocations(
            &MO_ALLOCATIONS,
            "MO",
            include_str!("frequency_allocations_mo.json"),
        ),
        "TW" => load_allocations(
            &TW_ALLOCATIONS,
            "TW",
            include_str!("frequency_allocations_tw.json"),
        ),
        "ITU3" | "ITU-3" => load_allocations(
            &ITU3_ALLOCATIONS,
            "ITU3",
            include_str!("frequency_allocations_itu3.json"),
        ),
        _ => Ok(&[]),
    }
}

fn load_allocations(
    cell: &'static OnceLock<Vec<FrequencyAllocationItem>>,
    region: &str,
    raw: &str,
) -> ApiResult<&'static [FrequencyAllocationItem]> {
    if let Some(items) = cell.get() {
        return Ok(items);
    }
    let mut items: Vec<FrequencyAllocationItem> =
        serde_json::from_str(raw).map_err(|error| ApiError::Internal(error.into()))?;
    for item in &mut items {
        item.region = region.to_string();
    }
    let _ = cell.set(items);
    Ok(cell.get().expect("frequency allocations initialized"))
}

fn normalize(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}
