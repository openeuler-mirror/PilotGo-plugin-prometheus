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
