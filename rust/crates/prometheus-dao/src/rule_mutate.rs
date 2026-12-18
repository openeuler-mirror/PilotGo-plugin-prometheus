//! 规则删除与更新（对应 `server/dao/rule.go` 的 DeleteRule / UpdateRule）。
//!
//! 原实现 `UpdateRule` 使用显式事务：
//! 1. `Model(&Rule{}).Where("id = ?").Select(...).Updates(alertItem)`
//! 2. `Where("rule_id = ?").Delete(&RuleTarget{})`
//! 3. 逐条 `OnConflict{DoNothing}` 插入新 target

use prometheus_common::Result;
use prometheus_db::store;
use prometheus_model::Rule;

use crate::rule_save::dedup_targets;

/// 删除规则（原 `dao.DeleteRule`），关联机器随规则内嵌一并删除（等价 CASCADE）。
pub fn delete_rule(record_id: &str) -> Result<()> {
    let db = store();
    let mut rules = db.rules.write().unwrap();
    if let Ok(id) = record_id.parse::<i32>() {
        rules.retain(|r| r.id != id);
    }
    Ok(())
}

/// 更新规则及机器列表（原 `dao.UpdateRule`）。
pub fn update_rule(record_id: i32, alert_item: &Rule) -> Result<()> {
    let db = store();
    let mut rules = db.rules.write().unwrap();
    let dst = match rules.iter_mut().find(|r| r.id == record_id) {
        Some(r) => r,
        None => return Ok(()),
    };

    dst.alert_name = alert_item.alert_name.clone();
    dst.custom_desc = alert_item.custom_desc.clone();
    dst.monitor_metrics = alert_item.monitor_metrics.clone();
    dst.alarm_threshold = alert_item.alarm_threshold.clone();
    dst.forsearch = alert_item.forsearch.clone();
    dst.severity = alert_item.severity.clone();

    // 先删除旧的 rule_target，再插入新的。
    dst.alert_targets.clear();
    let new_targets = {
        let mut seed = || db.next_rule_target_id();
        dedup_targets(record_id, &alert_item.alert_targets, &mut seed)
    };
    dst.alert_targets = new_targets;
    Ok(())
}
