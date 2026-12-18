//! API 路由注册（对应 `server/router/router.go` 的 `registerAPIs`）。

use axum::routing::{get, post};
use axum::Router;

use crate::handler_alert_query::query_search_alerts;
use crate::handler_alert_state::update_handle_state_handler;
use crate::handler_rule_add::{add_rule_handler, delete_rule_list_handler};
use crate::handler_rule_metrics::get_monitor_metrics_and_alert_level;
use crate::handler_rule_update::{query_rules_handler, update_rule_handler};
use crate::handler_runcommand::run_command;
use crate::handler_target::{db_targets, monitor_targets};
use crate::router_proxy::register_prometheus_proxy;
use crate::state::AppState;

/// 注册 `/plugin/prometheus/api` 下全部路由（原 `registerAPIs`）。
pub fn register_apis(router: Router<AppState>) -> Router<AppState> {
