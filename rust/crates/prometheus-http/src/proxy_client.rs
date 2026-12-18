//! Prometheus 反向代理请求构造。
//!
//! 对应 `server/httphandler/prometheusAPI.go`：
//! 每个 handler 从 gin Context 取出代理目标（`c.GetString("query")` 等），
//! 解析 URL 后把请求 Host/Path 改写到 `/api/v1/{endpoint}` 并转发。

use prometheus_common::{AppError, Result};

use crate::state::AppState;

/// Prometheus API 端点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromEndpoint {
    Query,
    QueryRange,
    Targets,
    Alerts,
}

impl PromEndpoint {
    /// gin Context 中保存代理地址的 key（原 `c.Set("query", ...)`）。
    pub fn context_key(&self) -> &'static str {
        match self {
            PromEndpoint::Query => "query",
            PromEndpoint::QueryRange => "query_range",
            PromEndpoint::Targets => "targets",
            PromEndpoint::Alerts => "alerts",
        }
    }

    /// 转发路径（原 `curr.Request.URL.Path = "api/v1/..."`）。
    pub fn api_path(&self) -> &'static str {
        match self {
            PromEndpoint::Query => "api/v1/query",
            PromEndpoint::QueryRange => "api/v1/query_range",
            PromEndpoint::Targets => "api/v1/targets",
            PromEndpoint::Alerts => "api/v1/alerts",
        }
    }
}

/// 解析代理目标地址（原 `url.Parse(remoteAddr)`）。
pub fn parse_remote_addr(remote_addr: &str) -> Result<String> {
    if remote_addr.is_empty() {
        return Err(AppError::biz("get reverse dest failed!"));
    }
    if !remote_addr.starts_with("http://") && !remote_addr.starts_with("https://") {
        return Err(AppError::biz(format!("invalid remote addr: {}", remote_addr)));
    }
    Ok(remote_addr.trim_end_matches('/').to_string())
}

/// 计算目标转发 URL（保留查询串）。
pub fn build_proxy_url(
    state: &AppState,
    endpoint: PromEndpoint,
    query_string: Option<&str>,
) -> Result<String> {
    let base = parse_remote_addr(&state.prometheus_base)?;
    let path = format!("{}/{}", base, endpoint.api_path());
    match query_string {
        Some(qs) if !qs.is_empty() => Ok(format!("{}?{}", path, qs)),
        _ => Ok(path),
    }
}

/// 将代理响应体解析为 JSON（对应转发后的透传响应）。
pub fn parse_prometheus_body(body: &str) -> Result<serde_json::Value> {
    serde_json::from_str(body).map_err(AppError::from)
}
