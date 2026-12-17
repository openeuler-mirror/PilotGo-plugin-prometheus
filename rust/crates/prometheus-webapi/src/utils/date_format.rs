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

/// 从 Unix 秒生成东八区时间字段。
pub fn parts_from_unix_seconds(secs: i64) -> DateParts {
    let offset = chrono::FixedOffset::east_opt(8 * 3600).unwrap();
    match Utc.timestamp_opt(secs, 0).single() {
        Some(utc) => {
            let local = utc.with_timezone(&offset);
            DateParts {
                year: local.year(),
                month: local.month(),
                day: local.day(),
                hours: local.hour(),
                minutes: local.minute(),
                seconds: local.second(),
                weekday: local.weekday().num_days_from_sunday(),
            }
        }
        None => DateParts::default(),
    }
}

/// 当前时间字段。
pub fn now_parts() -> DateParts {
    parts_from_unix_seconds(Utc::now().timestamp())
}

/// 补零（原 `$addZero`）。
pub fn add_zero(v: i32, size: usize) -> String {
    let mut s = v.to_string();
    while s.len() < size {
        s = format!("0{}", s);
    }
    s
}

/// 格式化时间（原 `formatDate`）。
pub fn format_date_parts(date: &DateParts, format_str: &str) -> String {
    let arr_week = ["日", "一", "二", "三", "四", "五", "六"];
    let w = (date.weekday as usize) % 7;
    let mut s = format_str.to_string();
    s = s.replace("yyyy", &date.year.to_string());
    s = s.replace("YYYY", &date.year.to_string());
    s = s.replace("yy", &add_zero(date.year % 100, 2));
    s = s.replace("YY", &add_zero(date.year % 100, 2));
    s = s.replace("mm", &add_zero(date.month as i32, 2));
    s = s.replace("MM", &add_zero(date.month as i32, 2));
    s = s.replace('m', &date.month.to_string());
    s = s.replace('M', &date.month.to_string());
    s = s.replace("dd", &add_zero(date.day as i32, 2));
    s = s.replace("DD", &add_zero(date.day as i32, 2));
    s = s.replace('d', &date.day.to_string());
    s = s.replace('D', &date.day.to_string());
    s = s.replace("hh", &add_zero(date.hours as i32, 2));
    s = s.replace("HH", &add_zero(date.hours as i32, 2));
    s = s.replace('h', &date.hours.to_string());
    s = s.replace('H', &date.hours.to_string());
    s = s.replace("ii", &add_zero(date.minutes as i32, 2));
    s = s.replace("II", &add_zero(date.minutes as i32, 2));
    s = s.replace('i', &date.minutes.to_string());
    s = s.replace('I', &date.minutes.to_string());
    s = s.replace("ss", &add_zero(date.seconds as i32, 2));
    s = s.replace("SS", &add_zero(date.seconds as i32, 2));
    s = s.replace('s', &date.seconds.to_string());
    s = s.replace('S', &date.seconds.to_string());
    s = s.replace('w', &date.weekday.to_string());
    s = s.replace('W', arr_week[w]);
    s
}

/// 以 Unix 秒时间戳按格式串输出。
pub fn format_date(unix_seconds: i64, format_str: &str) -> String {
    format_date_parts(&parts_from_unix_seconds(unix_seconds), format_str)
}

/// 返回当前时间字符串（辅助与后端时间对照）。
pub fn current_time_text() -> String {
    now_shanghai_string()
}
