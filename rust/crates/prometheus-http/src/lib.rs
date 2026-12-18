//! `prometheus-http`：HTTP 接口层（httphandler + router）。
//!
//! 对应 Go 版：
//! - `server/httphandler/alerthandler.go`   → [`handler_alert_query`]、[`handler_alert_state`]
//! - `server/httphandler/httptarget.go`     → [`handler_target`]
//! - `server/httphandler/prometheusAPI.go`  → [`handler_proxy`]、[`proxy_client`]
//! - `server/httphandler/rulehandler.go`    → [`handler_rule_add`]、[`handler_rule_update`]、[`handler_rule_metrics`]
//! - `server/httphandler/runresult.go`      → [`handler_runcommand`]
//! - `server/router/router.go`              → [`router`]、[`router_api`]、[`router_proxy`]、[`router_static`]

pub mod handler_alert_query;
pub mod handler_alert_state;
pub mod handler_proxy;
pub mod handler_rule_add;
pub mod handler_rule_metrics;
pub mod handler_rule_update;
