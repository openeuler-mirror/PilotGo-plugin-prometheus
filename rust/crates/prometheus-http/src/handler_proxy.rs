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
