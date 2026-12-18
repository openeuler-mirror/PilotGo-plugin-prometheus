//! 时间格式化辅助。
//!
//! 对应前端 `web/src/utils/dateFormat.ts` 的 `formatDate` 能力与后端日志时间格式化，
//! 采用 chrono 实现常见占位符（YYYY/MM/DD HH:mm:ss 等）。

use chrono::{Datelike, TimeZone, Timelike, Utc};

/// 从 Unix 秒时间戳生成本地（+08:00）时间字段。
pub fn unix_seconds_to_parts(unix_seconds: i64) -> TimeParts {
    let dt = Utc.timestamp_opt(unix_seconds, 0).single();
    match dt {
        Some(utc) => {
            let offset = chrono::FixedOffset::east_opt(8 * 3600).unwrap();
            let local = utc.with_timezone(&offset);
            TimeParts {
                year: local.year(),
                month: local.month(),
                day: local.day(),
                hour: local.hour(),
                minute: local.minute(),
                second: local.second(),
                weekday: local.weekday().num_days_from_sunday(),
            }
        }
        None => TimeParts::default(),
    }
}

/// 时间字段。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// 0=周日, 1=周一 ... 6=周六。
    pub weekday: u32,
}

/// 补零（原 `$addZero`）。
pub fn add_zero(v: i32, size: usize) -> String {
    let mut s = v.to_string();
    while s.len() < size {
        s = format!("0{}", s);
    }
    s
}

/// 格式化时间（模拟原 `formatDate(date, formatStr)`）。
pub fn format_date(parts: &TimeParts, format_str: &str) -> String {
    let week = ["日", "一", "二", "三", "四", "五", "六"];
    let w = (parts.weekday as usize) % 7;
    let mut out = format_str.to_string();
    out = out.replace("yyyy", &parts.year.to_string());
    out = out.replace("YYYY", &parts.year.to_string());
    out = out.replace("yy", &add_zero(parts.year % 100, 2));
    out = out.replace("YY", &add_zero(parts.year % 100, 2));
    out = out.replace("mm", &add_zero(parts.month as i32, 2));
    out = out.replace("MM", &add_zero(parts.month as i32, 2));
    out = out.replace("dd", &add_zero(parts.day as i32, 2));
    out = out.replace("DD", &add_zero(parts.day as i32, 2));
    out = out.replace("hh", &add_zero(parts.hour as i32, 2));
    out = out.replace("HH", &add_zero(parts.hour as i32, 2));
    out = out.replace("ii", &add_zero(parts.minute as i32, 2));
    out = out.replace("II", &add_zero(parts.minute as i32, 2));
    out = out.replace("ss", &add_zero(parts.second as i32, 2));
    out = out.replace("SS", &add_zero(parts.second as i32, 2));
    out = out.replace('W', week[w]);
    out = out.replace('w', &parts.weekday.to_string());
    out
}
