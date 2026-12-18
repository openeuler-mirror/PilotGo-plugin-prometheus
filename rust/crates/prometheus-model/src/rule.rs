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
    /// 告警阈值（原字段 AlarmThreshold，json: threshold）。
    #[serde(rename = "threshold", default)]
    pub alarm_threshold: String,
    /// 触发时长（原字段 Forsearch，json: duration）。
    #[serde(rename = "duration", default)]
    pub forsearch: String,
    /// 告警级别。
    #[serde(rename = "severity", default)]
    pub severity: String,
    /// 告警标签（uuid，写入 yaml 的 group label）。
    #[serde(rename = "alertLabel", default)]
    pub alert_label: String,
    /// 告警机器（外键 RuleId，约束 OnDelete:CASCADE）。
    #[serde(rename = "alertTargets", default)]
    pub alert_targets: Vec<RuleTarget>,
}

impl Rule {
    /// 清空 id 与机器列表，保留规则字段（用于新增/测试 yaml 构建）。
    pub fn fields_only(&self) -> Rule {
        Rule {
            id: 0,
            alert_name: self.alert_name.clone(),
            custom_desc: self.custom_desc.clone(),
            monitor_metrics: self.monitor_metrics.clone(),
            alarm_threshold: self.alarm_threshold.clone(),
            forsearch: self.forsearch.clone(),
            severity: self.severity.clone(),
            alert_label: self.alert_label.clone(),
            alert_targets: Vec::new(),
        }
    }

    /// 规则对应的监控机器 IP 列表（去重保持顺序）。
    pub fn target_ips(&self) -> Vec<String> {
        let mut ips = Vec::new();
        for t in &self.alert_targets {
            if !ips.contains(&t.ip) {
                ips.push(t.ip.clone());
            }
        }
        ips
    }
}

/// 规则-机器关联表（原 `model.RuleTarget`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RuleTarget {
    #[serde(rename = "id", default)]
    pub id: i32,
    #[serde(rename = "ruleId", default)]
    pub rule_id: i32,
    #[serde(rename = "ip", default)]
    pub ip: String,
    #[serde(rename = "uuid", default)]
    pub uuid: String,
}
