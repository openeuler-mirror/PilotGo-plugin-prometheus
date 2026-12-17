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
    let (firing, _) = search_alerts_firing(&filter).unwrap();
    assert_eq!(firing.len(), 1);
    let (completed, _) = search_alerts_completed(&filter).unwrap();
    assert_eq!(completed.len(), 1);

    update_handle_state(1, &Alert {
        handle_state: "已确认".to_string(),
        ..Default::default()
    })
    .unwrap();
    let (levels, _) = (get_alert_level().unwrap(), ());
    assert_eq!(levels.len(), 2);

    update_alert("cpu", "g1", "10.0.0.1", &Alert {
        alert_end_time: "2024-10-29 11:00:00".to_string(),
        ..Default::default()
    })
    .unwrap();
    let (_, wait_total) = search_alerts_wait_process(&AlertFilter::default()).unwrap();
    assert!(wait_total >= 0);
}

#[test]
fn test_rule_dao_flow() {
    reset_store();
    let rule = Rule {
        alert_name: "cpu high".to_string(),
        custom_desc: "desc".to_string(),
        monitor_metrics: "cpu使用率".to_string(),
        alarm_threshold: "80".to_string(),
        forsearch: "15".to_string(),
        severity: "严重".to_string(),
        alert_label: "label-1".to_string(),
        alert_targets: vec![RuleTarget {
            ip: "10.0.0.1".to_string(),
            uuid: "u1".to_string(),
            ..Default::default()
        }],
        ..Default::default()
    };
    save_rule_list(&rule).unwrap();
    assert!(save_rule_list(&rule).is_err());

    let mut q = PaginationQ::new(1, 10);
    q.normalize();
    let (page, total) = query_rules_page(&q).unwrap();
    assert_eq!(total, 1);
    assert_eq!(page[0].alert_targets.len(), 1);

    let (searched, _) = search_rules("严重", &q).unwrap();
    assert_eq!(searched.len(), 1);

    let all = query_rules().unwrap();
    assert_eq!(all.len(), 1);
    let others = query_rules_not_included_id(&all[0].id.to_string()).unwrap();
    assert!(others.is_empty());

    update_rule(all[0].id, &Rule {
        alert_name: "mem high".to_string(),
        severity: "警告".to_string(),
        alert_targets: vec![RuleTarget {
            ip: "10.0.0.2".to_string(),
            uuid: "u2".to_string(),
            ..Default::default()
        }],
        ..Default::default()
    })
    .unwrap();
    let updated = query_rules().unwrap();
    assert_eq!(updated[0].alert_name, "mem high");
    assert_eq!(updated[0].alert_targets[0].ip, "10.0.0.2");

    delete_rule(&updated[0].id.to_string()).unwrap();
    assert!(query_rules().unwrap().is_empty());
}

#[test]
fn test_target_dao_flow() {
    reset_store();
    assert!(get_prometheus_target().is_err());
    let target = PrometheusTarget {
        uuid: "u1".to_string(),
        target_ip: "10.0.0.1".to_string(),
        port: "9100".to_string(),
        ..Default::default()
    };
    add_prometheus_target(&target).unwrap();
    assert!(is_exist_target_uuid("u1").unwrap());
    assert_eq!(get_prometheus_target().unwrap(), vec!["10.0.0.1:9100"]);
    assert_eq!(query_prometheus_targets().unwrap().len(), 1);
    delete_prometheus_target(&target).unwrap();
    assert!(!is_exist_target_uuid("u1").unwrap());
}
