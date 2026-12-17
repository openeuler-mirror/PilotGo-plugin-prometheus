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
        series_name: Some(name.to_string()),
        ..Default::default()
    }
}

/// 面板 8：系统平均负载（1/5/15 分钟折线）。
pub fn panel_load_average() -> ChartPanel {
    ChartPanel {
        x: 0,
        y: 4,
        w: 8,
        h: 7,
        id: "8".to_string(),
        is_static: false,
        display: true,
        title: "系统平均负载".to_string(),
        query: ChartQuery {
            chart_type: "line".to_string(),
            range: true,
            is_chart: true,
            interval: Some(5),
            target: "value_series".to_string(),
            unit: String::new(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::Value::Null),
            sqls: vec![
                range_sql("node_load1{group=\"\",instance=\"{macIp}\"}", None, "1分钟"),
                range_sql("node_load5{group=\"\",instance=\"{macIp}\"}", None, "5分钟"),
                range_sql("node_load15{group=\"\",instance=\"{macIp}\"}", None, "15分钟"),
            ],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 9：内存信息（总内存/已用/可用）。
pub fn panel_memory_info() -> ChartPanel {
    ChartPanel {
        x: 8,
        y: 4,
        w: 8,
        h: 7,
        id: "9".to_string(),
        is_static: false,
        display: true,
        title: "内存信息".to_string(),
        query: ChartQuery {
            chart_type: "line".to_string(),
            range: true,
            is_chart: true,
            target: "byte2GB_series".to_string(),
            unit: "GiB".to_string(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::Value::Null),
            sqls: vec![
                range_sql("node_memory_MemTotal_bytes{group=\"\",instance=\"{macIp}\"}", Some(15), "总内存"),
                range_sql(
                    "node_memory_MemTotal_bytes{group=\"\",instance=\"{macIp}\"} - node_memory_MemAvailable_bytes{group=\"\",instance=\"{macIp}\"}",
                    Some(15),
                    "已用",
                ),
                range_sql("node_memory_MemAvailable_bytes{group=\"\",instance=\"{macIp}\"}", Some(15), "可用"),
            ],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 10：cpu 使用率（system/user/idle/iowait）。
pub fn panel_cpu_usage_line() -> ChartPanel {
    ChartPanel {
        x: 0,
        y: 11,
        w: 16,
        h: 7,
        id: "10".to_string(),
        is_static: false,
        display: true,
        title: "cpu使用率".to_string(),
        query: ChartQuery {
            chart_type: "line".to_string(),
            range: true,
            is_chart: true,
            target: "percent_series".to_string(),
            unit: "%".to_string(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::Value::Null),
            sqls: vec![
                range_sql("avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"system\"}[1m])) by (instance)", Some(15), "系统cpu使用率"),
                range_sql("avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"user\"}[1m])) by (instance)", Some(15), "用户cpu使用率"),
                range_sql("avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"idle\"}[1m])) by (instance)", Some(15), "单核cpu空闲率"),
                range_sql("avg(irate(node_cpu_seconds_total{group=\"\",instance=\"{macIp}\",mode=\"iowait\"}[1m])) by (instance)", Some(15), "磁盘io使用率"),
            ],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 11：磁盘总空间（表格）。
pub fn panel_disk_total() -> ChartPanel {
    let mut sql = range_sql(
        "node_filesystem_size_bytes{group=\"\",instance=\"{macIp}\",fstype=~\"ext4|xfs\"}/10^9",
        None,
        "",
    );
    sql.start = None;
    sql.end = None;
    sql.series_name = None;
    sql.column_list = vec![
        column("filesystem", "文件系统"),
        column("zone", "分区"),
        column("size", "空间大小(GB)"),
    ];
    sql.column_value = vec![
        column_value("filesystem", "item.metric.fstype", ""),
        column_value("zone", "item.metric.mountpoint", ""),
        column_value("size", "item.value[1]", "float"),
    ];
    ChartPanel {
        x: 0,
        y: 18,
        w: 8,
        h: 7,
        id: "11".to_string(),
        is_static: false,
        display: true,
        title: "磁盘总空间".to_string(),
        query: ChartQuery {
            chart_type: "table".to_string(),
            range: false,
            is_chart: false,
            interval: Some(5),
            target: "more_query".to_string(),
            sqls: vec![sql],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 12：各分区可用空间（表格）。
pub fn panel_disk_avail() -> ChartPanel {
    let mut sql1 = range_sql(
        "node_filesystem_avail_bytes {group=\"\",instance=\"{macIp}\",fstype=~\"ext4|xfs\"}",
        None,
        "",
    );
    sql1.start = None;
    sql1.end = None;
    sql1.series_name = None;
    sql1.column_list = vec![
        column("filesystem", "文件系统"),
        column("zone", "分区"),
        column("avail", "可用空间(GB)"),
    ];
    sql1.column_value = vec![
        column_value("filesystem", "item.metric.fstype", ""),
        column_value("zone", "item.metric.mountpoint", ""),
        column_value("avail", "item.value[1]", "byte"),
    ];

    let mut sql2 = range_sql(
        "1-(node_filesystem_free_bytes{group=\"\",instance=\"{macIp}\",fstype=~\"ext4|xfs\"} / node_filesystem_size_bytes{group=\"\",instance=\"{macIp}\",fstype=~\"ext4|xfs\"})",
        None,
        "",
    );
    sql2.start = None;
    sql2.end = None;
    sql2.series_name = None;
    sql2.column_list = vec![column("use", "使用率")];
    sql2.column_value = vec![column_value("use", "item.value[1]", "percent")];

    ChartPanel {
        x: 8,
        y: 18,
        w: 8,
        h: 7,
        id: "12".to_string(),
        is_static: false,
        display: true,
        title: "各分区可用空间".to_string(),
        query: ChartQuery {
            chart_type: "table".to_string(),
            range: false,
            is_chart: false,
            interval: Some(5),
            target: "more_query".to_string(),
            sqls: vec![sql1, sql2],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 13：磁盘读取容量。
pub fn panel_disk_read() -> ChartPanel {
    ChartPanel {
        x: 0,
        y: 25,
        w: 8,
        h: 7,
        id: "13".to_string(),
        is_static: false,
        display: true,
        title: "磁盘读取容量".to_string(),
        query: ChartQuery {
            chart_type: "line".to_string(),
            range: true,
            is_chart: true,
            target: "byte2KB_series".to_string(),
            unit: "kB/s".to_string(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::Value::Null),
            sqls: vec![range_sql(
                "rate(node_disk_read_bytes_total{group=\"\",instance=\"{macIp}\"}[1m])",
                Some(15),
                "读取",
            )],
            ..Default::default()
        },
        value: None,
    }
}

/// 面板 14：磁盘写入容量。
pub fn panel_disk_write() -> ChartPanel {
    let mut panel = panel_disk_read();
    panel.x = 8;
    panel.id = "14".to_string();
    panel.title = "磁盘写入容量".to_string();
    panel.query.sqls = vec![range_sql(
        "rate(node_disk_written_bytes_total{group=\"\",instance=\"{macIp}\"}[1m])",
        Some(15),
        "写入",
    )];
    panel
}

/// 面板 15：TCP 连接情况。
pub fn panel_tcp_status() -> ChartPanel {
    ChartPanel {
        x: 0,
        y: 32,
        w: 8,
        h: 7,
        id: "15".to_string(),
        is_static: false,
        display: true,
        title: "TCP连接情况".to_string(),
        query: ChartQuery {
            chart_type: "line".to_string(),
            range: true,
            is_chart: true,
            target: String::new(),
            unit: String::new(),
            float: 2,
            min: Some(serde_json::json!(0)),
            max: Some(serde_json::Value::Null),
            sqls: vec![
                range_sql("node_netstat_Tcp_CurrEstab{group=\"\",instance=\"{macIp}\"}", Some(15), "ESTABLISHED"),
                range_sql("node_sockstat_TCP_tw{group=\"\",instance=\"{macIp}\"}", Some(15), "TCP_tw"),
                range_sql("irate(node_netstat_Tcp_ActiveOpens{group=\"\",instance=\"{macIp}\"}[1m])", Some(15), "ActiveOpens"),
                range_sql("irate(node_netstat_Tcp_PassiveOpens{group=\"\",instance=\"{macIp}\"}[1m])", Some(15), "PassiveOpens"),
                range_sql("node_sockstat_TCP_alloc{group=\"\",instance=\"{macIp}\"}", Some(15), "TCP_alloc"),
                range_sql("node_sockstat_TCP_inuse{group=\"\",instance=\"{macIp}\"}", Some(15), "TCP_inuse"),
            ],
            ..Default::default()
        },
        value: None,
    }
}

/// 返回全部动态面板。
pub fn dynamic_panels() -> Vec<ChartPanel> {
    vec![
        panel_load_average(),
        panel_memory_info(),
        panel_cpu_usage_line(),
        panel_disk_total(),
        panel_disk_avail(),
        panel_disk_read(),
        panel_disk_write(),
        panel_tcp_status(),
    ]
}
