//! 待处理告警搜索（对应 `server/dao/alert.go` 的 `SearchAlertsWaitProcess`）。
//!
//! 原 SQL 采用两段查询再 `Or` 合并：
//! - 分支 A：`alert_end_time != '' AND handle_state = '已确认'` + 通用过滤（含 stateFilter）
//! - 分支 B：`alert_end_time != '' AND handle_state = '待确认'` + name/ip/level/time 过滤
//!   （若提供 stateFilter 则用 stateFilter 覆盖 '待确认'）

use prometheus_common::Result;
use prometheus_db::store;
use prometheus_model::Alert;

use crate::alert_filter::{sorted_desc, AlertFilter};

/// 匹配分支 A。
pub fn matches_part_a(a: &Alert, filter: &AlertFilter) -> Result<bool> {
    if a.alert_end_time.is_empty() || a.handle_state != "已确认" {
        return Ok(false);
    }
    filter.matches(a, true)
}

/// 匹配分支 B。
pub fn matches_part_b(a: &Alert, filter: &AlertFilter) -> Result<bool> {
    if a.alert_end_time.is_empty() {
        return Ok(false);
    }
    let state_ok = if filter.handle_state.is_empty() {
        a.handle_state == "待确认"
    } else {
        a.handle_state == filter.handle_state
    };
    if !state_ok {
        return Ok(false);
    }
    filter.matches(a, false)
}

/// 判断一条告警是否命中任一分值。
pub fn matches_wait_process(a: &Alert, filter: &AlertFilter) -> Result<bool> {
    Ok(matches_part_a(a, filter)? || matches_part_b(a, filter)?)
}

/// 搜索待处理告警（原 `dao.SearchAlertsWaitProcess`）。
pub fn search_alerts_wait_process(filter: &AlertFilter) -> Result<(Vec<Alert>, i64)> {
    let db = store();
    let list = db.alerts.read().unwrap();
    let mut result = Vec::new();
    for a in list.iter() {
        if matches_wait_process(a, filter)? {
            result.push(a.clone());
        }
    }
    let total = result.len() as i64;
    Ok((sorted_desc(result), total))
}
