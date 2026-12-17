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
        if !self.ip.is_empty() && !contains_ignore_case(&a.ip, &self.ip) {
            return false;
        }
        if !self.level.is_empty() && a.alert_level != self.level {
            return false;
        }
        if include_state && !self.handle_state.is_empty() && a.handle_state != self.handle_state {
            return false;
        }
        true
    }

    /// 时间区间过滤（原 `to_timestamp(alert_time, ...)` 比较）。
    pub fn matches_time(&self, a: &Alert) -> Result<bool> {
        if self.alert_start.is_complete() {
            let start = unix_time_to_shanghai(&self.alert_start.start)?;
            let end = unix_time_to_shanghai(&self.alert_start.end)?;
            if a.alert_time < start || a.alert_time > end {
                return Ok(false);
            }
        }
        if self.alert_end.is_complete() {
            let start = unix_time_to_shanghai(&self.alert_end.start)?;
            let end = unix_time_to_shanghai(&self.alert_end.end)?;
            if a.alert_end_time < start || a.alert_end_time > end {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// 完整匹配。
    pub fn matches(&self, a: &Alert, include_state: bool) -> Result<bool> {
        Ok(self.matches_basic(a, include_state) && self.matches_time(a)?)
    }

    /// 输出原 `queryFromDB` 对应的 SQL 片段描述。
    pub fn sql_segments(&self) -> Vec<String> {
        let mut segs = Vec::new();
        if !self.name.is_empty() {
            segs.push(format!("alert_name LIKE '%{}%'", self.name));
        }
        if !self.ip.is_empty() {
            segs.push(format!("ip LIKE '%{}%'", self.ip));
        }
        if !self.level.is_empty() {
            segs.push(format!("alert_level = '{}'", self.level));
        }
        if !self.handle_state.is_empty() {
            segs.push(format!("handle_state = '{}'", self.handle_state));
        }
        if self.alert_start.is_complete() {
            segs.push("to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') between start and end".to_string());
        }
        if self.alert_end.is_complete() {
            segs.push("to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') between start and end".to_string());
        }
        segs
    }
}

/// 按 id 倒序排序。
pub fn sorted_desc(mut items: Vec<Alert>) -> Vec<Alert> {
    items.sort_by(|a, b| b.id.cmp(&a.id));
    items
}
