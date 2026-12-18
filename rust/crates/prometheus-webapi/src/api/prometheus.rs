//! 前端调用的后端接口清单（对应 `web/src/api/prometheus.ts`）。
//!
//! 每个函数返回 [`RequestConfig`]，与 axios 调用一一对应。

use prometheus_model::web_api::{HttpMethod, RequestConfig};

use crate::api::request::build_request;

/// 获取指标列表（原 `getPromRules`）。
pub fn get_prom_rules() -> RequestConfig {
    build_request("/plugin/prometheus/api/targets", HttpMethod::Get, None, None)
}

/// 获取 prometheus 某一时间点的数据（原 `getPromeCurrent`）。
pub fn get_prome_current(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/query", HttpMethod::Get, Some(data), None)
}

/// 获取 prometheus 某一时间段的数据（原 `getPromeRange`）。
pub fn get_prome_range(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/query_range", HttpMethod::Get, Some(data), None)
}
