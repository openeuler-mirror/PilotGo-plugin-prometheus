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
