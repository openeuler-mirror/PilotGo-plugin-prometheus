//! 服务状态。
//!
//! 对应 Go 版 gin Context 中注入的 `query` / `query_range` / `targets` / `alerts`
//! 反向代理目标地址，统一由 [`AppState`] 提供。

use prometheus_config::config;

/// 应用状态（挂在 axum `with_state` 上）。
#[derive(Debug, Clone, Default)]
pub struct AppState {
    /// Prometheus 基础地址，如 `http://127.0.0.1:9090`。
    pub prometheus_base: String,
}

impl AppState {
    /// 从全局配置构造。
    pub fn from_config() -> Self {
        Self {
