//! 规则更新与查询 handler（对应 `server/httphandler/rulehandler.go` 中段）。

use axum::extract::Query;
use axum::Json;
use prometheus_common::{ApiResponse, PaginatedResponse, PaginationQ};
use prometheus_model::Rule;
use prometheus_service::rule_query::search_rules_service;
use prometheus_service::rule_service::update_rule;
use serde_json::Value;

use crate::params::RuleQuery;
use crate::response::to_value;

/// 更新告警规则（原 `UpdateRule`）。
pub async fn update_rule_handler(Json(item): Json<Rule>) -> Json<ApiResponse> {
    if item.alert_targets.is_empty() {
        return Json(ApiResponse::fail("请选择监控机器"));
    }
    match update_rule(&item) {
        Ok(()) => Json(ApiResponse::success(
            serde_json::Value::Null,
            "已更新告警配置",
        )),
        Err(e) => Json(ApiResponse::fail(&e.to_string())),
    }
}

/// 分页查询规则（原 `QueryRules`）。
pub async fn query_rules_handler(Query(q): Query<RuleQuery>) -> Json<Value> {
    let mut pq = PaginationQ {
        page: q.page.unwrap_or(0),
        page_size: q.page_size.unwrap_or(0),
        ..Default::default()
    };
    let search_args = q.search.clone().unwrap_or_default();
    match search_rules_service(&search_args, &pq) {
        Ok((resp_data, total_count)) => {
