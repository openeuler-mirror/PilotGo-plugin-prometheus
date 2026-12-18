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
