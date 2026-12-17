//! 时间格式化（对应 `web/src/utils/dateFormat.ts` 的 `formatDate` / `$addZero`）。
//!
//! 支持占位符：yyyy/YYYY/yy/YY/mm/MM/m/M/dd/DD/d/D/hh/HH/h/H/ii/II/i/I/ss/SS/s/S/w/W。

use chrono::{Datelike, TimeZone, Timelike, Utc};

use prometheus_common::time::now_shanghai_string;

/// 日期各部分。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    /// 0=周日 .. 6=周六。
    pub weekday: u32,
}
