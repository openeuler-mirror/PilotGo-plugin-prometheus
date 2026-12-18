//! Prometheus API 反向代理 handler（对应 `server/httphandler/prometheusAPI.go`）。
//!
//! 原实现使用 `httputil.NewSingleHostReverseProxy`；Rust 版通过 reqwest 转发
//! 查询串并透传 JSON 响应。

use axum::extract::{Query, State};
use axum::Json;
use prometheus_common::ApiResponse;
use serde_json::Value;

use crate::proxy_client::{build_proxy_url, parse_prometheus_body, PromEndpoint};
use crate::state::AppState;

/// 通用代理执行：转发 GET 请求到 Prometheus。
pub async fn proxy_request(
    state: &AppState,
    endpoint: PromEndpoint,
    query_string: Option<&str>,
) -> Value {
    let target_url = match build_proxy_url(state, endpoint, query_string) {
        Ok(u) => u,
        Err(e) => return serde_json::json!({"error": e.to_string()}),
    };
    let client = reqwest::Client::new();
    match client.get(&target_url).send().await {
        Ok(resp) => match resp.text().await {
            Ok(body) => parse_prometheus_body(&body)
                .unwrap_or_else(|e| serde_json::json!({"error": e.to_string()})),
            Err(e) => serde_json::json!({"error": e.to_string()}),
        },
        Err(e) => {
            tracing::error!("proxy to {} failed: {}", target_url, e);
            serde_json::json!({"error": e.to_string()})
        }
    }
}

/// 构造查询串（保留所有参数）。
pub fn encode_query(map: &std::collections::HashMap<String, String>) -> String {
    let mut pairs: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect();
    pairs.sort();
    pairs.join("&")
}

/// `GET /query`（原 `Query`）。
pub async fn query(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Json<Value> {
    let qs = encode_query(&params);
    let qs = if qs.is_empty() { None } else { Some(qs.as_str()) };
    Json(proxy_request(&state, PromEndpoint::Query, qs).await)
}

/// `GET /query_range`（原 `QueryRange`）。
pub async fn query_range(
    State(state): State<AppState>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Json<Value> {
    let qs = encode_query(&params);
    let qs = if qs.is_empty() { None } else { Some(qs.as_str()) };
    Json(proxy_request(&state, PromEndpoint::QueryRange, qs).await)
}

/// `GET /targets`（原 `Targets`）。
pub async fn targets(State(state): State<AppState>) -> Json<Value> {
    Json(proxy_request(&state, PromEndpoint::Targets, None).await)
}

/// `GET /alerts`（原 `Alerts`）。
pub async fn alerts(State(state): State<AppState>) -> Json<Value> {
    Json(proxy_request(&state, PromEndpoint::Alerts, None).await)
}

/// 代理失败时的统一包装（辅助）。
pub fn proxy_error_response(msg: &str) -> Json<ApiResponse> {
    Json(ApiResponse::fail(msg))
}
