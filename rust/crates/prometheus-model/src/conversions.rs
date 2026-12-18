//! 模型之间的转换与辅助实现。
//!
//! 覆盖 Go 版中分散的字段搬运逻辑：规则 → YAML 规则项、
//! 后端告警 → 前端告警、查询参数解析等。

use crate::alert::Alert;
use crate::alert_response::AlertResponse;
use crate::rule::Rule;
use crate::rule_yaml::AlertRule;
use crate::web_alert::WebAlert;
use crate::web_host::WebHost;

impl From<&Alert> for WebAlert {
    fn from(a: &Alert) -> Self {
        WebAlert {
            id: a.id,
            ip: a.ip.clone(),
            alert_name: a.alert_name.clone(),
            level: a.alert_level.clone(),
            alert_time: a.alert_time.clone(),
            alert_end_time: a.alert_end_time.clone(),
            handle_state: a.handle_state.clone(),
            summary: a.summary.clone(),
            description: a.description.clone(),
        }
    }
}

impl From<&Rule> for AlertRule {
    fn from(r: &Rule) -> Self {
        AlertRule::build(
            &r.alert_name,
            "",
            &format!("{}s", r.forsearch),
            &r.severity,
            &r.monitor_metrics,
            &r.custom_desc,
            "",
        )
    }
}

impl Rule {
    /// 构造规则对应的 alert key，用于同步去重。
    pub fn alert_key(&self) -> String {
        format!("{}--{}", self.alert_name, self.alert_label)
    }
}

impl AlertResponse {
    /// 构造远端告警 key（原 `getAlertKey`）。
    pub fn alert_key(&self) -> String {
        format!(
            "{}--{}--{}",
            self.labels.alert_name,
            self.labels.group,
            self.instance_ip()
        )
    }
}

impl Alert {
    /// 构造数据库告警 key（原 `getDBAlertKey`）。
    pub fn db_key(&self) -> String {
        format!("{}--{}--{}", self.alert_name, self.group_id, self.ip)
    }
}

impl From<&WebHost> for crate::rule::RuleTarget {
    fn from(h: &WebHost) -> Self {
        h.to_rule_target()
    }
}
