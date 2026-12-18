//! 规则项构建辅助（对应 `server/service/ruletemplate.go` 中重复出现的构造代码）。
//!
//! 把 `Rule` / 模板信息拼装成 `AlertRule`，供 add/delete/update 三处 yaml 构建复用。

use prometheus_model::{AlertRule, Rule};

use crate::rule_template::alert_template;

/// 依据规则信息与模板生成 YAML 规则项。
pub fn build_rule_item(alert_name: &str, metrics: &str, threshold: &str, label_key: &str, forsearch: &str, severity: &str) -> AlertRule {
    let tmpl = alert_template(metrics, threshold, label_key);
    AlertRule::build(
        alert_name,
        &tmpl.expression,
        &format!("{}s", forsearch),
        severity,
        metrics,
        &tmpl.description,
        &tmpl.summary,
    )
}

/// 从数据库 `Rule` 构建 YAML 规则项（使用 rule.alert_label 作为 group）。
