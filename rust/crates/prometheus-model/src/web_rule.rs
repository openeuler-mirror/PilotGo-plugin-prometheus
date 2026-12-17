//! 前端规则表单模型。
//!
//! 对应 `web/src/types/rule.ts` 的 `interface ConfigRule`。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 规则表单（原 `ConfigRule` 接口，带 `[key: string]: unknown` 扩展字段）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebConfigRule {
    #[serde(default)]
    pub id: Option<i32>,
    #[serde(default)]
    pub metrics: String,
    #[serde(default)]
    pub ips: Option<Vec<String>>,
    #[serde(default)]
    pub batches: Vec<Value>,
    #[serde(default)]
    pub batches_str: String,
    #[serde(rename = "alertTargets", default)]
    pub alert_targets: Vec<Value>,
    #[serde(rename = "alertHostIds", default)]
    pub alert_host_ids: Option<String>,
    #[serde(rename = "alertLabel", default)]
    pub alert_label: String,
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    #[serde(default)]
    pub duration: Value,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub input_severity: Option<String>,
    #[serde(default)]
    pub threshold: Value,
    #[serde(rename = "desc", default)]
    pub desc: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

impl WebConfigRule {
    /// 表单默认值（对应 `addRule.vue` 中 `reactive<ConfigRule>` 初始值）。
    pub fn form_default() -> Self {
        Self {
            id: None,
            metrics: String::new(),
            ips: Some(Vec::new()),
            batches: Vec::new(),
            batches_str: String::new(),
            alert_targets: Vec::new(),
            alert_host_ids: None,
            alert_label: String::new(),
            alert_name: String::new(),
            duration: Value::String("15".to_string()),
            severity: String::new(),
            input_severity: Some(String::new()),
            threshold: Value::String(String::new()),
            desc: String::new(),
            extra: serde_json::Map::new(),
        }
    }

    /// 阈值文本（用于校验）。
    pub fn threshold_text(&self) -> String {
        value_to_text(&self.threshold)
    }

    /// 时长文本（用于校验）。
    pub fn duration_text(&self) -> String {
        value_to_text(&self.duration)
    }

    /// 转换为后端规则模型。
    pub fn to_rule(&self) -> crate::rule::Rule {
        crate::rule::Rule {
            id: self.id.unwrap_or(0),
            alert_name: self.alert_name.clone(),
            custom_desc: self.desc.clone(),
            monitor_metrics: self.metrics.clone(),
            alarm_threshold: self.threshold_text(),
            forsearch: self.duration_text(),
            severity: self.severity.clone(),
            alert_label: self.alert_label.clone(),
            alert_targets: Vec::new(),
        }
    }
}

fn value_to_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
