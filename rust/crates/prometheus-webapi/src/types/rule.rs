//! `web/src/types/rule.ts`：规则表单接口。
//!
//! 前端接口字段：id?/metrics/ips?/batches/batches_str/alertTargets/alertHostIds?/
//! alertLabel/alertName/duration/severity/input_severity?/threshold/desc + 任意扩展键。

pub use prometheus_model::web_rule::WebConfigRule;

/// 前端规则表单类型别名（原 `interface ConfigRule`）。
pub type ConfigRule = WebConfigRule;

/// 构造新增规则表单默认值。
pub fn new_config_rule() -> ConfigRule {
    ConfigRule::form_default()
}

/// 解析规则表单 JSON。
pub fn parse_config_rule(json: &str) -> Result<ConfigRule, serde_json::Error> {
    serde_json::from_str(json)
}

/// 校验必填字段（与 `addRule.vue` 中 rules 对应）。
pub fn required_fields_missing(form: &ConfigRule) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if form.alert_name.trim().is_empty() {
        missing.push("alertName");
    }
    if form.metrics.trim().is_empty() {
        missing.push("metrics");
    }
    if form.severity.trim().is_empty() && form.input_severity.as_deref().unwrap_or("").is_empty() {
        missing.push("severity");
    }
    if form.desc.trim().is_empty() {
        missing.push("desc");
    }
    missing
}
