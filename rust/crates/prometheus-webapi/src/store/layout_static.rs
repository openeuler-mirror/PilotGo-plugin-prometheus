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
        title: "运行时间".to_string(),
        query: ChartQuery {
            sqls: vec![ChartSql {
                sql: "(time()-node_boot_time_seconds{group=\"\",instance=\"{macIp}\"})/(60*60*24)".to_string(),
                ..Default::default()
            }],
            chart_type: "value".to_string(),
            range: false,
            is_value: true,
            is_chart: false,
            interval: Some(5),
            target: "value_series".to_string(),
            unit: "天".to_string(),
            float: 2,
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 1：CPU 核数。
pub fn panel_cpu_cores() -> ChartPanel {
    ChartPanel {
        x: 2,
        y: 0,
        w: 2,
        h: 4,
        id: "1".to_string(),
        is_static: true,
        display: true,
        title: "CPU核数".to_string(),
        query: ChartQuery {
            sqls: vec![ChartSql {
                sql: "count(count(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"system\"}) by (cpu))".to_string(),
                ..Default::default()
            }],
            chart_type: "value".to_string(),
            is_value: true,
            interval: Some(5),
            target: "value_series".to_string(),
            unit: "个".to_string(),
            float: 0,
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 2：内存总量。
pub fn panel_memory_total() -> ChartPanel {
    ChartPanel {
        x: 4,
        y: 0,
        w: 2,
        h: 4,
        id: "2".to_string(),
        is_static: true,
        display: true,
        title: "内存总量".to_string(),
        query: ChartQuery {
            sqls: vec![ChartSql {
                sql: "node_memory_MemTotal_bytes{group=\"\",instance=\"{macIp}\"}".to_string(),
                ..Default::default()
            }],
            chart_type: "value".to_string(),
            is_value: true,
            interval: Some(5),
            target: "byte2GB_series".to_string(),
            unit: "GiB".to_string(),
            float: 2,
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 3：当前打开的文件描述符。
pub fn panel_filefd() -> ChartPanel {
    ChartPanel {
        x: 6,
        y: 0,
        w: 2,
        h: 4,
        id: "3".to_string(),
        is_static: true,
        display: true,
        title: "当前打开的文件描述符".to_string(),
        query: ChartQuery {
            sqls: vec![ChartSql {
                sql: "node_filefd_allocated{group=\"\",instance=\"{macIp}\"}".to_string(),
                ..Default::default()
            }],
            chart_type: "value".to_string(),
            is_value: true,
            interval: Some(5),
            target: "num_series".to_string(),
            unit: "K".to_string(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::json!(9)),
            color: Vec::new(),
            ..Default::default()
        },
        value: None,
    }
}

/// 仪表盘色彩渐变。
pub fn gauge_colors(c0: &str, c1: &str) -> Vec<ColorStop> {
    vec![
        ColorStop { offset: 0.0, color: c0.to_string() },
        ColorStop { offset: 1.0, color: c1.to_string() },
    ]
}

/// 面板 4：CPU 总使用率。
pub fn panel_cpu_usage() -> ChartPanel {
    ChartPanel {
        x: 8,
        y: 0,
        w: 2,
        h: 4,
        id: "4".to_string(),
        is_static: true,
        display: true,
        title: "CPU总使用率".to_string(),
        query: ChartQuery {
            sqls: vec![ChartSql {
                sql: "100 - (avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"idle\"}[5m])) * 100)".to_string(),
                ..Default::default()
            }],
            chart_type: "gauge".to_string(),
            is_chart: true,
            interval: Some(5),
            target: "percent_series".to_string(),
            unit: "%".to_string(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::json!(100)),
            color: gauge_colors("#2988f1", "#6bccff"),
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 5：CPU iowait。
pub fn panel_cpu_iowait() -> ChartPanel {
    let mut panel = panel_cpu_usage();
    panel.x = 10;
    panel.id = "5".to_string();
    panel.title = "CPU iowait".to_string();
    panel.query.sqls = vec![ChartSql {
        sql: "avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"iowait\"}[5m])) * 100".to_string(),
        ..Default::default()
    }];
    panel.query.color = gauge_colors("#965af2", "#cc8dfa");
    panel
}

/// 面板 6：内存使用率。
pub fn panel_memory_usage() -> ChartPanel {
    let mut panel = panel_cpu_usage();
    panel.x = 12;
    panel.id = "6".to_string();
    panel.title = "内存使用率".to_string();
    panel.query.sqls = vec![ChartSql {
        sql: "(1 - (node_memory_MemAvailable_bytes{group=\"\",instance=\"{macIp}\"} / (node_memory_MemTotal_bytes{group=\"\",instance=\"{macIp}\"})))* 100".to_string(),
        ..Default::default()
    }];
    panel.query.color = gauge_colors("#eb9509", "#febf50");
    panel
}

/// 面板 7：根分区使用率。
pub fn panel_root_usage() -> ChartPanel {
    let mut panel = panel_cpu_usage();
    panel.x = 14;
    panel.id = "7".to_string();
    panel.title = "根分区使用率".to_string();
    panel.query.sqls = vec![ChartSql {
        sql: "100 - ((node_filesystem_avail_bytes{group=\"\",instance=\"{macIp}\",mountpoint=\"/\",fstype=~\"ext4|xfs\"} * 100) / node_filesystem_size_bytes {group=\"\",instance=\"{macIp}\",mountpoint=\"/\",fstype=~\"ext4|xfs\"})".to_string(),
        ..Default::default()
    }];
    panel.query.color = gauge_colors("#00c59d", "#1de3cf");
    panel
}

/// 返回全部固定面板。
pub fn static_panels() -> Vec<ChartPanel> {
    vec![
        panel_uptime(),
        panel_cpu_cores(),
        panel_memory_total(),
        panel_filefd(),
        panel_cpu_usage(),
        panel_cpu_iowait(),
        panel_memory_usage(),
        panel_root_usage(),
    ]
}

/// 构造表格列定义（辅助用于动态面板）。
pub fn column(prop: &str, label: &str) -> ChartColumn {
    ChartColumn {
        prop: prop.to_string(),
        label: label.to_string(),
    }
}

/// 构造表格列取值规则。
pub fn column_value(prop: &str, value: &str, value_type: &str) -> ChartColumnValue {
    ChartColumnValue {
        prop: prop.to_string(),
        value: value.to_string(),
        value_type: value_type.to_string(),
    }
}
