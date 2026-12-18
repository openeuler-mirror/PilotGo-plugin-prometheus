//! 告警规则数据库模型。
//!
//! 对应 `server/model/rule.go` 的 `Rule` 与 `RuleTarget`。

use serde::{Deserialize, Serialize};

/// 告警规则（原 `model.Rule`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Rule {
    #[serde(rename = "id", default)]
    pub id: i32,
    /// 告警名称（uniqueIndex:idx_alert, length:100）。
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    /// 自定义描述（原字段 CustomDesc，json: desc）。
    #[serde(rename = "desc", default)]
    pub custom_desc: String,
    /// 监控指标（原字段 MonitorMetrics，json: metrics）。
    #[serde(rename = "metrics", default)]
    pub monitor_metrics: String,
