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
