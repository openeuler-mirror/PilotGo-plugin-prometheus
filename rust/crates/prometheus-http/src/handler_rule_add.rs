//! 规则新增与删除 handler（对应 `server/httphandler/rulehandler.go` 前半部分）。

use axum::extract::Query;
use axum::Json;
use prometheus_common::ApiResponse;
use prometheus_model::Rule;
use prometheus_service::rule_service::{add_rule, delete_rule_list};

use crate::params::RuleDeleteQuery;

/// 新增告警规则（原 `AddRuleHandler`）。
pub async fn add_rule_handler(Json(alert_item): Json<Rule>) -> Json<ApiResponse> {
    if alert_item.alert_targets.is_empty() {
        return Json(ApiResponse::fail("请选择监控机器"));
    }
    match add_rule(&alert_item) {
        Ok(()) => Json(ApiResponse::success(
            serde_json::Value::Null,
            "添加告警配置成功",
        )),
