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

/// labels 字段（原匿名 struct `{Severity, Metric}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertRuleLabels {
    #[serde(rename = "severity", default)]
    pub severity: String,
    #[serde(rename = "metric", default)]
    pub metric: String,
}

/// annotations 字段（原匿名 struct `{Description, Summary}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertRuleAnnotations {
    #[serde(rename = "description", default)]
    pub description: String,
    #[serde(rename = "summary", default)]
    pub summary: String,
}

/// rules 文件中一条规则（原 `model.AlertRule`）。
///
/// 原 Go 中 `Forsearch` 为 `interface{}`，yaml tag 为 `for`，json tag 为 `duration`。
/// 此处使用 [`serde_json::Value`] 以同时容纳字符串与数字。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertRule {
    #[serde(rename = "alert", default)]
    pub alert_name: String,
    #[serde(rename = "expr", default)]
    pub expression: String,
    #[serde(rename = "for", default)]
    pub forsearch: serde_json::Value,
    #[serde(default)]
    pub labels: AlertRuleLabels,
    #[serde(default)]
    pub annotations: AlertRuleAnnotations,
}

impl AlertRule {
    /// 构造规则项。
    pub fn build(
        alert_name: &str,
        expression: &str,
        forsearch: &str,
        severity: &str,
        metric: &str,
        description: &str,
        summary: &str,
    ) -> Self {
        Self {
            alert_name: alert_name.to_string(),
            expression: expression.to_string(),
            forsearch: serde_json::Value::String(forsearch.to_string()),
            labels: AlertRuleLabels {
                severity: severity.to_string(),
                metric: metric.to_string(),
            },
            annotations: AlertRuleAnnotations {
                description: description.to_string(),
                summary: summary.to_string(),
            },
        }
    }
}

impl AlertRuleYaml {
    /// 构造单个 group 的 rules 文件。
    pub fn single_group(rule_name: &str, alert_rules: Vec<AlertRule>) -> Self {
        Self {
            groups: vec![AlertRules {
                rule_name: rule_name.to_string(),
                alert_rules,
            }],
        }
    }

    /// 序列化为 yaml 文本。
    pub fn to_yaml_string(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }
}
