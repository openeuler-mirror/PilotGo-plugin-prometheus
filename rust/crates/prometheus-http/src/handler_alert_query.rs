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
