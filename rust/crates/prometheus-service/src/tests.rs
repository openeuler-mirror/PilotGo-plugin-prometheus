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
