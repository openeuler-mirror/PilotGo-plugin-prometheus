//! prometheus-model 单元测试。

use crate::alert::Alert;
use crate::alert_response::{AlertLabels, AlertResponse, AlertsResponse};
use crate::rule::Rule;
use crate::rule_yaml::AlertRule;
use crate::web_rule::WebConfigRule;

#[test]
fn test_alert_serde_tags() {
    let alert = Alert {
        id: 1,
        alert_name: "cpu high".to_string(),
        ip: "10.0.0.1".to_string(),
        alert_end_time: String::new(),
        ..Default::default()
    };
    let json = serde_json::to_value(&alert).unwrap();
    assert_eq!(json["alertName"], "cpu high");
    assert_eq!(json["alertEndTime"], "");
    assert!(alert.is_firing());
    assert_eq!(alert.db_key(), "cpu high----10.0.0.1");
}

#[test]
fn test_alert_response_key() {
    let resp = AlertResponse {
        labels: AlertLabels {
            alert_name: "mem".to_string(),
            group: "g1".to_string(),
            instance: "10.0.0.2:9100".to_string(),
            ..Default::default()
        },
        state: "firing".to_string(),
        active_at: "2024-10-29T08:00:00.123456789Z".to_string(),
        ..Default::default()
    };
    assert!(resp.is_firing());
    assert_eq!(resp.instance_ip(), "10.0.0.2");
    assert_eq!(resp.alert_key(), "mem--g1--10.0.0.2");
}

#[test]
fn test_alerts_response_firing_filter() {
    let mut resp = AlertsResponse::default();
    resp.status = "success".to_string();
    resp.data.alerts.push(AlertResponse {
        state: "firing".to_string(),
        ..Default::default()
    });
    resp.data.alerts.push(AlertResponse {
        state: "pending".to_string(),
        ..Default::default()
    });
    assert!(resp.is_success());
    assert_eq!(resp.firing_alerts().len(), 1);
}

#[test]
fn test_alert_rule_yaml_roundtrip() {
    let rule_yaml = crate::rule_yaml::AlertRuleYaml::single_group(
        "监控规则",
        vec![AlertRule::build(
            "cpu",
            "up == 0",
            "15s",
            "严重",
            "cpu使用率",
            "desc",
            "summary",
        )],
    );
    let text = rule_yaml.to_yaml_string().unwrap();
    assert!(text.contains("alert: cpu"));
    assert!(text.contains("for: 15s"));
    let decoded: crate::rule_yaml::AlertRuleYaml = serde_yaml::from_str(&text).unwrap();
    assert_eq!(decoded.groups.len(), 1);
}

#[test]
fn test_web_config_rule_default() {
    let form = WebConfigRule::form_default();
    assert_eq!(form.duration_text(), "15");
    let rule = form.to_rule();
    assert_eq!(rule.forsearch, "15");
    let rule2 = Rule {
        alert_targets: vec![
            crate::rule::RuleTarget {
                ip: "1.1.1.1".to_string(),
                ..Default::default()
            },
            crate::rule::RuleTarget {
                ip: "1.1.1.1".to_string(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    assert_eq!(rule2.target_ips().len(), 1);
}
