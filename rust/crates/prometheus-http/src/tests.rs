//! prometheus-http 单元测试。

use crate::handler_alert_query::parse_alert_time_range;
use crate::handler_runcommand::resolve_command;
use crate::params::{AlertQuery, RuleQuery};
use crate::proxy_client::{build_proxy_url, parse_remote_addr, PromEndpoint};
use crate::router_api::api_paths;
use crate::router_proxy::proxy_route_paths;
use crate::router_static::is_api_request;
use crate::state::AppState;

#[test]
fn test_state_and_proxy_url() {
    let state = AppState::new("http://127.0.0.1:9090");
    assert_eq!(
        build_proxy_url(&state, PromEndpoint::Query, Some("query=up")).unwrap(),
        "http://127.0.0.1:9090/api/v1/query?query=up"
    );
    assert_eq!(PromEndpoint::Query.context_key(), "query");
    assert!(parse_remote_addr("").is_err());
    assert!(parse_remote_addr("http://x:9090").is_ok());
}

#[test]
fn test_parse_alert_time_range() {
    let raw = Some("{\"start\":\"1\",\"end\":\"2\"}".to_string());
    let range = parse_alert_time_range(&raw).unwrap();
    assert_eq!(range.start, "1");
    assert_eq!(range.end, "2");
    let none = parse_alert_time_range(&None).unwrap();
    assert!(none.start.is_empty());
    assert!(parse_alert_time_range(&Some("bad".to_string())).is_err());
}

#[test]
fn test_resolve_command() {
    assert!(resolve_command("install").unwrap().contains("node_exporter"));
    assert!(resolve_command("uninstall").unwrap().contains("yum remove"));
    assert!(resolve_command("other").is_err());
}

#[test]
fn test_routes_metadata() {
    assert_eq!(api_paths().len(), 9);
    assert_eq!(proxy_route_paths().len(), 4);
    assert!(is_api_request("/plugin/prometheus/api/ruleQuery"));
    assert!(!is_api_request("/plugin/prometheus/rule"));
}

#[test]
fn test_query_param_defaults() {
    let q = AlertQuery::default();
    assert!(q.alert_name.is_none());
    let r = RuleQuery::default();
    assert!(r.search.is_none());
}
