//! 规则新增（对应 `server/dao/rule.go` 的 `SaveRuleList`）。
//!
//! 原实现使用 gorm 事务：先 Insert rule，再对每条 alert_targets 执行
//! `OnConflict{DoNothing}` 插入 rule_target。

use prometheus_common::{AppError, Result, DUPLICATE_KEY_MSG};
use prometheus_db::store;
use prometheus_model::{Rule, RuleTarget};

/// 判断两条规则是否违反复合唯一索引 `idx_alert`。
pub fn violates_unique(existing: &Rule, incoming: &Rule) -> bool {
    existing.alert_name == incoming.alert_name
        && existing.custom_desc == incoming.custom_desc
        && existing.monitor_metrics == incoming.monitor_metrics
        && existing.alarm_threshold == incoming.alarm_threshold
        && existing.forsearch == incoming.forsearch
