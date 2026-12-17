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
