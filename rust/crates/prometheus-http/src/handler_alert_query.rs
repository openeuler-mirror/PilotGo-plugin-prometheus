//! 告警列表查询 handler（对应 `server/httphandler/alerthandler.go` 的 `QuerySearchAlerts`）。

use axum::extract::Query;
use axum::Json;
use prometheus_common::{ApiResponse, PaginatedResponse, PaginationQ, ALERT_STATES};
use prometheus_dao::alert_query::query_alerts;
use prometheus_model::AlertTime;
use prometheus_service::alert_search::search_alerts;
use prometheus_utils::page::data_paging;
use serde_json::Value;

use crate::params::AlertQuery;
use crate::response::to_value;

/// 解析 alertStart/alertEnd JSON 字符串。
pub fn parse_alert_time_range(raw: &Option<String>) -> Result<AlertTime, String> {
    match raw {
        Some(s) if !s.is_empty() => {
            serde_json::from_str::<AlertTime>(s).map_err(|e| e.to_string())
        }
        _ => Ok(AlertTime::default()),
    }
}

/// 告警查询（原 `QuerySearchAlerts`），返回统一 JSON 结果。
pub async fn query_search_alerts(Query(q): Query<AlertQuery>) -> Json<Value> {
    let mut pq = PaginationQ {
        page: q.page.unwrap_or(0),
        page_size: q.page_size.unwrap_or(0),
        ..Default::default()
    };

    let name_filter = q.alert_name.clone().unwrap_or_default();
    let ip_filter = q.ip.clone().unwrap_or_default();
    let level_filter = q.level.clone().unwrap_or_default();
    let state_filter = q.handle_state.clone().unwrap_or_default();
    let alert_status = q.state.clone().unwrap_or_default();
    let search_args = q.search.clone().unwrap_or_default();

    let as_time = match parse_alert_time_range(&q.alert_start) {
        Ok(v) => v,
        Err(e) => return clean_json(fail(&e)),
    };
    let ae_time = match parse_alert_time_range(&q.alert_end) {
        Ok(v) => v,
        Err(e) => return clean_json(fail(&e)),
    };

    let paged = q.paged.clone().unwrap_or_default();
    let searching = search_args == "true";

    if paged == "false" {
        return query_response(
            searching,
            &name_filter,
            &ip_filter,
            &level_filter,
            &state_filter,
            &alert_status,
            as_time,
            ae_time,
            &mut pq,
            false,
        );
    }

    query_response(
        searching,
        &name_filter,
        &ip_filter,
        &level_filter,
        &state_filter,
        &alert_status,
        as_time,
