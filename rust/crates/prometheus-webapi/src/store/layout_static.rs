//! 监控大屏固定面板（i=0..7）。
//!
//! 对应 `web/src/store/charts.ts` 中前 8 个 `static: true` 的 layout_option 项：
//! 运行时间、CPU 核数、内存总量、文件描述符、CPU 总使用率、CPU iowait、
//! 内存使用率、根分区使用率。

use prometheus_model::web_chart::{
    ChartColumn, ChartColumnValue, ChartPanel, ChartQuery, ChartSql, ColorStop,
};

/// 通用主机查询过滤模板。
pub fn host_query(expr: &str) -> String {
    expr.to_string()
}

/// 面板 0：运行时间。
pub fn panel_uptime() -> ChartPanel {
    ChartPanel {
        x: 0,
        y: 0,
        w: 2,
        h: 4,
        id: "0".to_string(),
        is_static: true,
        display: true,
