//! 告警查询条件（对应 `server/dao/alert.go` 的 `queryFromDB`）。
//!
//! 携带 name/ip/level/state 与两个时间区间，提供内存匹配逻辑，
//! 并保留原 SQL 片段以便对照。

use prometheus_common::Result;
use prometheus_model::{Alert, AlertTime};
use prometheus_utils::string::contains_ignore_case;
use prometheus_utils::timestamp::unix_time_to_shanghai;

/// 告警过滤条件。
#[derive(Debug, Clone, Default)]
pub struct AlertFilter {
    pub name: String,
    pub ip: String,
    pub level: String,
    pub handle_state: String,
    pub alert_start: AlertTime,
    pub alert_end: AlertTime,
}

impl AlertFilter {
    /// 构造过滤条件。
    pub fn new(
        name: &str,
        ip: &str,
        level: &str,
        handle_state: &str,
        alert_start: AlertTime,
        alert_end: AlertTime,
    ) -> Self {
        Self {
            name: name.to_string(),
            ip: ip.to_string(),
            level: level.to_string(),
            handle_state: handle_state.to_string(),
            alert_start,
            alert_end,
        }
    }

    /// 基础过滤（name LIKE / ip LIKE / level = / 可选 state =）。
    pub fn matches_basic(&self, a: &Alert, include_state: bool) -> bool {
        if !self.name.is_empty() && !contains_ignore_case(&a.alert_name, &self.name) {
            return false;
        }
