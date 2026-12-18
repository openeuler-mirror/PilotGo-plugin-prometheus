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
        && existing.severity == incoming.severity
}

/// 构造去重后的机器列表，模拟 `clause.OnConflict{DoNothing}`。
pub fn dedup_targets(rule_id: i32, targets: &[RuleTarget], id_seed: &mut dyn FnMut() -> i32) -> Vec<RuleTarget> {
    let mut out: Vec<RuleTarget> = Vec::new();
    for t in targets {
        if out.iter().any(|x| x.ip == t.ip && x.uuid == t.uuid) {
            continue;
        }
        out.push(RuleTarget {
            id: id_seed(),
            rule_id,
            ip: t.ip.clone(),
            uuid: t.uuid.clone(),
        });
    }
    out
}

/// 新增规则及其机器列表（原 `dao.SaveRuleList`）。
pub fn save_rule_list(item: &Rule) -> Result<()> {
    let db = store();
    let mut rules = db.rules.write().unwrap();
    if rules.iter().any(|r| violates_unique(r, item)) {
        return Err(AppError::biz(DUPLICATE_KEY_MSG));
    }
    let rule_id = db.next_rule_id();
    let targets = {
        let mut seed = || db.next_rule_target_id();
        dedup_targets(rule_id, &item.alert_targets, &mut seed)
    };
    let res = Rule {
        id: rule_id,
        alert_name: item.alert_name.clone(),
        custom_desc: item.custom_desc.clone(),
        monitor_metrics: item.monitor_metrics.clone(),
        alarm_threshold: item.alarm_threshold.clone(),
        forsearch: item.forsearch.clone(),
        severity: item.severity.clone(),
        alert_label: item.alert_label.clone(),
        alert_targets: targets,
    };
    rules.push(res);
    Ok(())
}
    };
    let res = Rule {
        id: rule_id,
        alert_name: item.alert_name.clone(),
        custom_desc: item.custom_desc.clone(),
        monitor_metrics: item.monitor_metrics.clone(),
        alarm_threshold: item.alarm_threshold.clone(),
        forsearch: item.forsearch.clone(),
        severity: item.severity.clone(),
        alert_label: item.alert_label.clone(),
        alert_targets: targets,
    };
    rules.push(res);
    Ok(())
}
