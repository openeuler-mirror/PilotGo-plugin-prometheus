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
