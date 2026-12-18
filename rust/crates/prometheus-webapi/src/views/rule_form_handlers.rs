//! 规则表单交互处理（对应 `web/src/views/ruleForm/addRule.vue` 中
//! `changeHost`、`changeLevel`、`changeHostType`、`handleAlertLevel`）。

use serde_json::Value;

use prometheus_model::web_host::WebHost;
use prometheus_model::web_rule::WebConfigRule;

/// 处理主机选中（原 `changeHost`）：按 ip 找到 host 并生成 `{hostId, ip}` 目标列表。
pub fn change_host(form: &mut WebConfigRule, hosts: &[WebHost], selected_ips: &[String]) {
    let mut checked_hosts: Vec<Value> = Vec::new();
    for ip in selected_ips {
        if let Some(host) = hosts.iter().find(|h| h.target_ip == *ip) {
            checked_hosts.push(serde_json::json!({
                "hostId": host.host_id,
                "ip": host.target_ip
            }));
        }
    }
    form.alert_targets = checked_hosts;
}

/// 选择告警级别方式变化（原 `changeLevel`）：清空 severity 与 input_severity。
pub fn change_level(form: &mut WebConfigRule) {
    form.severity.clear();
    form.input_severity = Some(String::new());
}

/// 主机选择方式切换（原 `changeHostType`）：清空 batches 与 ips。
pub fn change_host_type(form: &mut WebConfigRule) {
    form.batches.clear();
    form.ips = Some(Vec::new());
}

/// 根据监控指标更新阈值单位与默认阈值（原 `handleAlertLevel`）。
///
/// 返回更新后的 unit。
pub fn handle_alert_level(form: &mut WebConfigRule, value: &str) -> String {
    form.threshold = Value::String(String::new());
    let mut unit = String::from("%");
    if matches!(value, "cpu使用率" | "内存使用率" | "磁盘容量" | "") {
        unit = "%".to_string();
    }
    if matches!(value, "网络流入" | "网络流出") {
        unit = "KB".to_string();
    }
    if value == "TCP连接数" {
        unit = "个".to_string();
    }
    if value == "服务器宕机" {
        unit = "0".to_string();
        form.threshold = Value::String("0".to_string());
    }
    unit
}

/// 切换自定义级别开关（原 `showLevelInput.value = true/false`）。
pub fn toggle_custom_level(show: bool) -> &'static str {
    if show {
        "input"
    } else {
        "select"
    }
}
