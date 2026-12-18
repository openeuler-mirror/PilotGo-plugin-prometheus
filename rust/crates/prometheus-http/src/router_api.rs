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
    tracing::info!("router register");

    // prometheus api 代理。
    let api = register_prometheus_proxy(Router::new());

    // prometheus 配置文件 http 方式获取监控 target。
    let db_target = Router::new().route("/target", get(db_targets));

    // prometheus target crud。
    let mgr_instance = Router::new()
        .route("/run", post(run_command))
        .route("/monitorlist", get(monitor_targets));

    // prometheus alert rule manager。
    let rule_manager = Router::new()
        .route("/ruleAdd", post(add_rule_handler))
        .route("/ruleQuery", get(query_rules_handler))
        .route("/ruleDelete", get(delete_rule_list_handler))
        .route("/ruleUpdate", post(update_rule_handler))
        .route("/ruleMetrics", get(get_monitor_metrics_and_alert_level));

    // prometheus alert manager。
    let mgr_alert = Router::new()
        .route("/alertQuery", get(query_search_alerts))
        .route("/alertUpdateState", post(update_handle_state_handler));

    let merged = api
        .merge(db_target)
        .merge(mgr_instance)
        .merge(rule_manager)
        .merge(mgr_alert);

    router.nest("/plugin/prometheus/api", merged)
}

/// 返回 API 路径列表（用于测试/文档）。
pub fn api_paths() -> Vec<&'static str> {
    vec![
        "/plugin/prometheus/api/run",
        "/plugin/prometheus/api/monitorlist",
        "/plugin/prometheus/api/ruleAdd",
        "/plugin/prometheus/api/ruleQuery",
        "/plugin/prometheus/api/ruleDelete",
        "/plugin/prometheus/api/ruleUpdate",
        "/plugin/prometheus/api/ruleMetrics",
        "/plugin/prometheus/api/alertQuery",
        "/plugin/prometheus/api/alertUpdateState",
    ]
}
