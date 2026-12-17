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
