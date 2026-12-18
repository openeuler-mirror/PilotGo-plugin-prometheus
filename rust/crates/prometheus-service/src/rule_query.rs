//! 规则查询服务（对应 `server/service/ruleservice.go` 的 SearchRules / GetRuleLevel）。
//!
//! 同时包含内置规则级别的合并去重逻辑（`removeDuplicates`）。

use std::collections::HashSet;

use prometheus_common::{PaginationQ, Result, DEFAULT_RULE_LEVELS};
use prometheus_dao::rule_level::get_rule_level;
use prometheus_dao::rule_query::{query_rules_page, search_rules};
use prometheus_model::Rule;

/// 搜索/分页规则（原 `service.SearchRules`）。
pub fn search_rules_service(search_args: &str, query_str: &PaginationQ) -> Result<(Vec<Rule>, i32)> {
    let (rule_list, total_count) = if !search_args.is_empty() {
        search_rules(search_args, query_str)?
    } else {
        query_rules_page(query_str)?
    };
    Ok((rule_list, total_count as i32))
}

/// 获取规则级别（内置级别 + 数据库已有级别去重合并）（原 `service.GetRuleLevel`）。
pub fn get_rule_levels() -> Vec<String> {
    let level_list: Vec<String> = DEFAULT_RULE_LEVELS
        .iter()
        .map(|s| s.to_string())
        .collect();
    match get_rule_level() {
        Ok(query_result) => remove_duplicates(&level_list, &query_result),
        Err(_) => level_list,
    }
}

/// 去重合并（保持 item 优先、顺序稳定）（原 `removeDuplicates`）。
pub fn remove_duplicates(item: &[String], b: &[String]) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut query_result = Vec::new();
    for s in item {
        if seen.insert(s.clone()) {
            query_result.push(s.clone());
        }
    }
    for s in b {
        if seen.insert(s.clone()) {
            query_result.push(s.clone());
        }
    }
    query_result
}
