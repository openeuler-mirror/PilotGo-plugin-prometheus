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
