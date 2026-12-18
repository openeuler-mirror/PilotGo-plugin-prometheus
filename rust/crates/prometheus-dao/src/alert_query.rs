//! 告警查询：全量、活跃、已完成（对应 `server/dao/alert.go`）。

use prometheus_common::Result;
use prometheus_db::store;
use prometheus_model::Alert;

use crate::alert_filter::{sorted_desc, AlertFilter};

/// 查询全部告警（id 倒序）及总数（原 `dao.QueryAlerts`）。
pub fn query_alerts() -> Result<(Vec<Alert>, i32)> {
    let db = store();
    let list = db.alerts.read().unwrap();
    let items = sorted_desc(list.clone());
    let total = items.len() as i32;
    Ok((items, total))
}

/// 搜索活跃告警：`alert_end_time = ''`（原 `dao.SearchAlertsFiring`）。
pub fn search_alerts_firing(filter: &AlertFilter) -> Result<(Vec<Alert>, i64)> {
    let db = store();
    let list = db.alerts.read().unwrap();
    let mut result = Vec::new();
    for a in list.iter().filter(|a| a.alert_end_time.is_empty()) {
        if filter.matches(a, true)? {
            result.push(a.clone());
        }
    }
    let total = result.len() as i64;
    Ok((sorted_desc(result), total))
}

/// 搜索已完成告警：`handle_state = '已完成'`（原 `dao.SearchAlertsCompleted`）。
pub fn search_alerts_completed(filter: &AlertFilter) -> Result<(Vec<Alert>, i64)> {
    let db = store();
    let list = db.alerts.read().unwrap();
    let mut result = Vec::new();
    for a in list.iter().filter(|a| a.handle_state == "已完成") {
        if filter.matches(a, true)? {
            result.push(a.clone());
        }
    }
    let total = result.len() as i64;
    Ok((sorted_desc(result), total))
}

/// 搜索全部告警（无状态基条件）（原 `dao.SearchAlerts`）。
pub fn search_alerts(filter: &AlertFilter) -> Result<(Vec<Alert>, i64)> {
    let db = store();
    let list = db.alerts.read().unwrap();
    let mut result = Vec::new();
    for a in list.iter() {
        if filter.matches(a, true)? {
            result.push(a.clone());
        }
    }
    let total = result.len() as i64;
    Ok((sorted_desc(result), total))
}
