//! HTTP 查询参数模型。
//!
//! 对应各 handler 通过 gin `ShouldBindQuery` / `Query` 读取的参数。

use serde::Deserialize;

/// 告警查询参数（对应 `QuerySearchAlerts`）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AlertQuery {
    #[serde(default)]
    pub page: Option<i32>,
    #[serde(default, alias = "size", alias = "pageSize")]
    pub page_size: Option<i32>,
    #[serde(default)]
    pub paged: Option<String>,
    #[serde(rename = "alertName", default)]
    pub alert_name: Option<String>,
