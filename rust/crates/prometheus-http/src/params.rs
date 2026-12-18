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
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(rename = "handleState", default)]
    pub handle_state: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(rename = "alertStart", default)]
    pub alert_start: Option<String>,
    #[serde(rename = "alertEnd", default)]
    pub alert_end: Option<String>,
    #[serde(default)]
    pub search: Option<String>,
}

/// 规则查询参数（对应 `QueryRules`）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RuleQuery {
    #[serde(default)]
    pub page: Option<i32>,
    #[serde(default, alias = "size", alias = "pageSize")]
    pub page_size: Option<i32>,
    #[serde(default)]
    pub search: Option<String>,
}

/// 规则删除参数。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RuleDeleteQuery {
    #[serde(default)]
    pub id: String,
}

/// 远程命令查询参数（对应 `RunCommand` 的 `type`）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RunCommandQuery {
    #[serde(rename = "type", default)]
    pub command_kind: String,
}

/// 通用分页参数（对应 `monitorlist` / `ruleMetrics` 等）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PagedQuery {
    #[serde(default)]
    pub paged: Option<String>,
    #[serde(default)]
    pub page: Option<i32>,
    #[serde(default, alias = "size", alias = "pageSize")]
    pub page_size: Option<i32>,
}
