//! 上海时区时间计算工具。
//!
//! 对应 `server/utils/timeStamp.go` 的 `UnixTimeToShanghai` /
//! `ShanghaiTimeToUnixMillis` 以及 `alertservice.go` 的时间格式化逻辑。
//! 与 Go 版 `time.LoadLocation("Asia/Shanghai")` 等价，使用固定 +08:00 偏移。

use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};

use crate::error::{AppError, Result};

/// 返回东八区固定偏移对象。
pub fn shanghai_offset() -> FixedOffset {
    FixedOffset::east_opt(8 * 3600).expect("valid shanghai offset")
}

/// 毫秒时间戳（字符串）转上海时间字符串 `YYYY-MM-DD HH:MM:SS`。
pub fn unix_millis_to_shanghai(unix_millis: &str) -> Result<String> {
    let unix_int: i64 = unix_millis
        .parse()
        .map_err(|e: std::num::ParseIntError| AppError::TimeParse(e.to_string()))?;
    let seconds = unix_int / 1000;
    let nanos = ((unix_int % 1000) * 1_000_000) as u32;
    let utc = Utc
        .timestamp_opt(seconds, nanos)
        .single()
        .ok_or_else(|| AppError::TimeParse(format!("invalid unix millis {}", unix_int)))?;
    let cst = utc.with_timezone(&shanghai_offset());
    Ok(cst.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// 当前上海时间 `YYYY-MM-DD HH:MM:SS`。
pub fn now_shanghai_string() -> String {
    let now = Utc::now().with_timezone(&shanghai_offset());
    now.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 解析日期 `YYYY-MM-DD` 并返回对应 UTC 毫秒时间戳（原 `ShanghaiTimeToUnixMillis`）。
pub fn date_text_to_unix_millis(date_text: &str) -> i64 {
    match NaiveDateTime::parse_from_str(
        &format!("{} 00:00:00", date_text),
        "%Y-%m-%d %H:%M:%S",
    ) {
        Ok(naive) => {
            let dt: DateTime<FixedOffset> =
                shanghai_offset().from_local_datetime(&naive).single().unwrap_or_else(|| {
                    shanghai_offset()
                        .from_utc_datetime(&naive)
                });
            dt.timestamp() * 1000 + dt.timestamp_subsec_millis() as i64
        }
        Err(_) => 0,
    }
}

/// RFC3339（含纳秒）时间转上海时间字符串（原 `utcTimeToAsia`）。
pub fn rfc3339_to_shanghai(utc_time_text: &str) -> Result<String> {
    let parsed = DateTime::parse_from_rfc3339(utc_time_text)
        .map_err(|e| AppError::TimeParse(format!("parse activeAt `{}` failed: {}", utc_time_text, e)))?;
    let cst = parsed.with_timezone(&shanghai_offset());
    Ok(cst.format("%Y-%m-%d %H:%M:%S").to_string())
}
