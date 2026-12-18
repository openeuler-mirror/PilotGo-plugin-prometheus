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
