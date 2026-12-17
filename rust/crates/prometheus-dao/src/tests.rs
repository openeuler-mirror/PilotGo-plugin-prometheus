//! prometheus-dao 单元测试。

use prometheus_common::PaginationQ;
use prometheus_db::store;
use prometheus_model::{Alert, AlertTime, PrometheusTarget, Rule, RuleTarget};

use crate::alert_filter::AlertFilter;
use crate::alert_query::{query_alerts, search_alerts_completed, search_alerts_firing};
use crate::alert_save::{save_alert_list, update_alert};
use crate::alert_state::{get_alert_level, update_handle_state};
use crate::alert_wait::search_alerts_wait_process;
use crate::rule_mutate::{delete_rule, update_rule};
use crate::rule_query::{query_rules, query_rules_not_included_id, query_rules_page, search_rules};
use crate::rule_save::save_rule_list;
use crate::target_mutate::{add_prometheus_target, delete_prometheus_target, is_exist_target_uuid};
use crate::target_query::{get_prometheus_target, query_prometheus_targets};

fn reset_store() {
    store().clear();
}

#[test]
fn test_alert_dao_flow() {
    reset_store();
    save_alert_list(&Alert {
        alert_name: "cpu".to_string(),
        group_id: "g1".to_string(),
        ip: "10.0.0.1".to_string(),
        alert_level: "严重".to_string(),
        ..Default::default()
    })
    .unwrap();
    save_alert_list(&Alert {
        alert_name: "mem".to_string(),
        group_id: "g1".to_string(),
        ip: "10.0.0.2".to_string(),
        alert_level: "警告".to_string(),
        alert_end_time: "2024-10-29 10:00:00".to_string(),
        handle_state: "已完成".to_string(),
        ..Default::default()
    })
    .unwrap();

    let (all, total) = query_alerts().unwrap();
    assert_eq!(total, 2);
    assert_eq!(all[0].id, 2);

    let filter = AlertFilter::new("", "", "", "", AlertTime::default(), AlertTime::default());
