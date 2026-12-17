//! prometheus-service 单元测试。

use prometheus_common::{
    CmdResult, ExtentionKind, METRIC_CPU, METRIC_DELAY, METRIC_MEMORY, METRIC_TCP_NUM,
};
use prometheus_db::store;
use prometheus_model::{AlertTime, Rule, RuleTarget};

use crate::alert_search::{describe_alert_status, search_alerts};
use crate::alert_sync::{get_alert_key, get_db_alert_key, utc_time_to_asia};
use crate::extentions::get_extentions;
use crate::permissions::permission_signatures;
use crate::prometheus::target::prometheus_targets_update;
use crate::rule_query::{get_rule_levels, remove_duplicates};
use crate::rule_template::alert_template;
use crate::rule_yaml_test::test_data_join_to_yaml;
use crate::runresult::{process_result, result_opt_stdout};

#[test]
fn test_alert_template_all_metrics() {
    let cpu = alert_template(METRIC_CPU, "80", "label");
    assert!(cpu.expression.contains("node_cpu_seconds_total"));
    assert!(cpu.description.contains("80"));
    let mem = alert_template(METRIC_MEMORY, "70", "label");
    assert!(mem.expression.contains("node_memory_MemFree_bytes"));
    let delay = alert_template(METRIC_DELAY, "0", "label");
    assert_eq!(delay.expression, "up{group='label'} == 0");
    let tcp = alert_template(METRIC_TCP_NUM, "1000", "label");
    assert!(tcp.expression.contains("node_netstat_Tcp_CurrEstab"));
    assert_eq!(alert_template("unknown", "1", "l").expression, "");
}

#[test]
fn test_extentions_and_permissions() {
    let exts = get_extentions();
    assert_eq!(exts.len(), 5);
    assert_eq!(exts[0].kind, ExtentionKind::Machine);
    assert!(exts[0].url.contains("type=install"));
    assert_eq!(exts[2].kind, ExtentionKind::Page);
    assert_eq!(
        permission_signatures(),
        vec!["monitor_operate/button".to_string(), "monitor/menu".to_string()]
    );
}

#[test]
fn test_rule_levels_and_dedup() {
    store().clear();
    let levels = get_rule_levels();
    assert_eq!(levels.len(), 4);
    let merged = remove_duplicates(
        &["a".to_string(), "b".to_string()],
        &["b".to_string(), "c".to_string()],
    );
    assert_eq!(merged, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
}

#[test]
fn test_alert_keys_and_time() {
    let time = utc_time_to_asia("2024-10-29T08:00:00Z").unwrap();
    assert_eq!(time, "2024-10-29 16:00:00");
    let rule = Rule {
        alert_name: "cpu".to_string(),
        monitor_metrics: METRIC_CPU.to_string(),
        alarm_threshold: "80".to_string(),
        forsearch: "15".to_string(),
        severity: "严重".to_string(),
        ..Default::default()
    };
    let yaml = test_data_join_to_yaml(&rule, "label-1");
    assert_eq!(yaml.groups[0].rule_name, "test");
    assert_eq!(yaml.groups[0].alert_rules.len(), 1);
    assert!(get_db_alert_key(&prometheus_model::Alert::default()).contains("--"));
    let resp = prometheus_model::AlertResponse::default();
    assert!(get_alert_key(&resp).contains("--"));
    assert_eq!(describe_alert_status("活跃"), "alert_end_time = ''");
}

#[test]
fn test_runresult_processing() {
    store().clear();
    let res = CmdResult {
        machine_uuid: "u1".to_string(),
        machine_ip: "10.0.0.1".to_string(),
        stdout: "安装成功".to_string(),
        ..Default::default()
    };
    assert!(result_opt_stdout(&res));
    process_result(&res, "install").unwrap();
    let objects = prometheus_targets_update().unwrap();
    assert!(!objects.is_empty());

    let search = search_alerts("", "", "", "", "活跃", AlertTime::default(), AlertTime::default());
    assert!(search.is_ok());

    let rule = Rule {
        id: 99,
        alert_name: "r".to_string(),
        alert_label: "l".to_string(),
        alert_targets: vec![RuleTarget {
            ip: "10.0.0.9".to_string(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let _ = rule.target_ips();
    let _ = get_extentions();
}
