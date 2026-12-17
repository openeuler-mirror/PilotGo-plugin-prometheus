//! Prometheus rules 文件 YAML 结构。
//!
//! 对应 `server/model/rule.go` 的 `AlertRuleYaml` / `AlertRules` / `AlertRule`。

use serde::{Deserialize, Serialize};

/// rules 文件顶层结构（原 `model.AlertRuleYaml`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertRuleYaml {
    #[serde(default)]
    pub groups: Vec<AlertRules>,
}

/// rules 文件中的一个 group（原 `model.AlertRules`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertRules {
    #[serde(rename = "name", default)]
    pub rule_name: String,
    #[serde(rename = "rules", default)]
    pub alert_rules: Vec<AlertRule>,
}
