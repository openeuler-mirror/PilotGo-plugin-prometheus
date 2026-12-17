//! 规则查询（对应 `server/dao/rule.go` 的 Query*）。

use prometheus_common::{PaginationQ, Result};
use prometheus_db::store;
use prometheus_model::Rule;

use crate::paginate::paginate;

/// 确保规则的 AlertTargets 是空数组而不是 null（对应 Go 循环修正）。
pub fn normalize_targets(rules: &mut [Rule]) {
    for r in rules.iter_mut() {
        if r.alert_targets.is_empty() {
            r.alert_targets = Vec::new();
        }
    }
}

/// 分页查询规则（原 `dao.QueryRulesPage`）。
pub fn query_rules_page(query_str: &PaginationQ) -> Result<(Vec<Rule>, i64)> {
    let db = store();
    let rules = db.rules.read().unwrap();
    let mut items: Vec<Rule> = rules.clone();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    let total = items.len() as i64;
    let mut page = paginate(&items, query_str.page, query_str.page_size);
    normalize_targets(&mut page);
    Ok((page, total))
}

/// 按级别搜索规则并分页（原 `dao.SearchRules`）。
pub fn search_rules(search_args: &str, query_str: &PaginationQ) -> Result<(Vec<Rule>, i64)> {
    let db = store();
    let rules = db.rules.read().unwrap();
    let mut items: Vec<Rule> = rules
        .iter()
        .filter(|r| r.severity == search_args)
        .cloned()
        .collect();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    let total = items.len() as i64;
    let mut page = paginate(&items, query_str.page, query_str.page_size);
    normalize_targets(&mut page);
    Ok((page, total))
}

/// 查询全部规则（id 倒序，预加载 alert_targets）（原 `dao.QueryRules`）。
pub fn query_rules() -> Result<Vec<Rule>> {
    let db = store();
    let rules = db.rules.read().unwrap();
    let mut items: Vec<Rule> = rules.clone();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    normalize_targets(&mut items);
    Ok(items)
}

/// 查询除指定 id 外的规则（原 `dao.QueryRulesNotIncludedId`）。
pub fn query_rules_not_included_id(record_id: &str) -> Result<Vec<Rule>> {
    let db = store();
    let rules = db.rules.read().unwrap();
    let exclude = record_id.parse::<i32>().ok();
    let mut items: Vec<Rule> = rules
        .iter()
        .filter(|r| Some(r.id) != exclude)
        .cloned()
        .collect();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    normalize_targets(&mut items);
    Ok(items)
}
