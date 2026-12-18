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
