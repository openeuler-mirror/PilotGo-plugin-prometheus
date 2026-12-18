//! `prometheus-model`：Go 服务端模型、Prometheus 响应模型与前端数据模型。
//!
//! 映射关系：
//! - `server/model/alert.go`  → [`alert`]、[`alert_response`]
//! - `server/model/common.go` → [`common`]
//! - `server/model/rule.go`   → [`rule`]、[`rule_yaml`]
//! - `web/src/types/*.ts`     → [`web_alert`]、[`web_host`]、[`web_rule`]
//! - `web/src/store/charts.ts`→ [`web_chart`]
//! - 前后端交互 DTO          → [`dto`]、[`web_api`]、[`prom_query`]

pub mod alert;
pub mod alert_response;
pub mod common;
pub mod conversions;
pub mod dto;
pub mod prom_query;
pub mod rule;
pub mod rule_yaml;
pub mod web_alert;
pub mod web_api;
pub mod web_chart;
pub mod web_host;
pub mod web_rule;

pub use alert::{Alert, AlertTime};
pub use alert_response::{
    AlertAnnotations, AlertLabels, AlertResponse, AlertsData, AlertsResponse,
};
pub use common::{ObjectLabels, PaginationQ, PrometheusObject, PrometheusTarget};
pub use dto::{
    AlertSearchQuery, RuleMetricsData, RunCommandBody, SearchItem, UpdateStateBody,
};
pub use rule::{Rule, RuleTarget};
pub use rule_yaml::{
    AlertRule, AlertRuleAnnotations, AlertRuleLabels, AlertRuleYaml, AlertRules,
};

#[cfg(test)]
mod tests;
