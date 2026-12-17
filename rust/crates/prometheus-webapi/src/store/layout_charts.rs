//! 监控大屏动态图表/表格面板（i=8..15）。
//!
//! 对应 `web/src/store/charts.ts` 中 `static: false` 的 8 个面板：
//! 系统平均负载、内存信息、cpu使用率、磁盘总空间、各分区可用空间、
//! 磁盘读取容量、磁盘写入容量、TCP连接情况。

use prometheus_model::web_chart::{ChartPanel, ChartQuery, ChartSql};

use crate::store::layout_static::{column, column_value, host_query};

/// 当前时间窗口的起始秒（默认 2 小时前）。
fn start_ts() -> i64 {
    chrono::Utc::now().timestamp() - 60 * 60 * 2
}

/// 当前时间窗口的结束秒。
fn end_ts() -> i64 {
    chrono::Utc::now().timestamp()
}

/// 构造范围查询 SQL 项。
fn range_sql(sql: &str, step: Option<i64>, name: &str) -> ChartSql {
    ChartSql {
        sql: host_query(sql),
        start: Some(start_ts()),
        end: Some(end_ts()),
        step,
