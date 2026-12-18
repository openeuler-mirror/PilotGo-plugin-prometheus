//! 监控目标查询（对应 `server/dao/target.go` 的查询函数）。

use prometheus_common::{AppError, Result};
use prometheus_db::store;
use prometheus_model::PrometheusTarget;

/// 获取 "ip:port" 形式的目标列表（原 `dao.GetPrometheusTarget`）。
pub fn get_prometheus_target() -> Result<Vec<String>> {
    let db = store();
    let list = db.targets.read().unwrap();
    if list.is_empty() {
        return Err(AppError::biz("ip targets is null"));
    }
    let mut items: Vec<&PrometheusTarget> = list.iter().collect();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(items.into_iter().map(|t| t.addr()).collect())
}

/// 查询全部监控目标（id 倒序）（原 `dao.QueryPrometheusTargets`）。
pub fn query_prometheus_targets() -> Result<Vec<PrometheusTarget>> {
    let db = store();
    let list = db.targets.read().unwrap();
    let mut items: Vec<PrometheusTarget> = list.clone();
    items.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(items)
}

/// 查询目标对应的原始 SQL。
pub fn select_targets_sql() -> &'static str {
    "SELECT * FROM prometheus_target ORDER BY id DESC"
}
