//! 图表数据工具（对应 `web/src/components/index.ts` 的数据处理函数部分）。
//!
//! - `startTime` / `endTime`
//! - `filterProm`：过滤 Prometheus 查询结果
//! - `deepClone`：深拷贝
//! - `filterNonEmptyObjects` / `nestedArray`
//! - `handle_byte`：字节单位换算

use serde_json::Value;

/// 默认起始时间（秒）：当前 - 2 小时。
pub fn start_time() -> i64 {
    chrono::Utc::now().timestamp() - 60 * 60 * 2
}

/// 默认结束时间（秒）：当前时间。
pub fn end_time() -> i64 {
    chrono::Utc::now().timestamp()
}
