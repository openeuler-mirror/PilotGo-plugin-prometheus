//! 表结构元信息与 AutoMigrate 语句。
//!
//! 对应四个模型结构体的 gorm 映射：
//! - `PrometheusTarget` → 表 `prometheus_target`
//! - `Rule`             → 表 `rule`
//! - `RuleTarget`       → 表 `rule_target`（外键 rule_id，OnDelete CASCADE）
//! - `Alert`            → 表 `alert`（联合唯一索引 idx_alerts）
//!
//! 注意 gorm NamingStrategy 设置了 `SingularTable: true`（见 db.go）。

/// 表名：监控目标。
pub const TABLE_PROMETHEUS_TARGET: &str = "prometheus_target";
/// 表名：告警规则。
pub const TABLE_RULE: &str = "rule";
/// 表名：规则-机器关联。
pub const TABLE_RULE_TARGET: &str = "rule_target";
/// 表名：告警。
pub const TABLE_ALERT: &str = "alert";

/// 表列定义。
#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: &'static str,
    pub sql_type: &'static str,
    pub nullable: bool,
    pub primary_key: bool,
    pub auto_increment: bool,
}

/// 表元信息。
#[derive(Debug, Clone)]
pub struct TableDef {
    pub name: &'static str,
    pub columns: Vec<ColumnDef>,
    pub unique_index: Option<&'static str>,
    pub unique_columns: Vec<&'static str>,
}

/// 返回全部表定义。
pub fn tables() -> Vec<TableDef> {
    vec![
        TableDef {
            name: TABLE_PROMETHEUS_TARGET,
            columns: vec![
                ColumnDef { name: "id", sql_type: "bigint", nullable: false, primary_key: true, auto_increment: true },
                ColumnDef { name: "uuid", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "target_ip", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "port", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
            ],
            unique_index: None,
            unique_columns: Vec::new(),
        },
        TableDef {
            name: TABLE_RULE,
            columns: vec![
                ColumnDef { name: "id", sql_type: "bigint", nullable: false, primary_key: true, auto_increment: true },
                ColumnDef { name: "alert_name", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "custom_desc", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "monitor_metrics", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "alarm_threshold", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "forsearch", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "severity", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "alert_label", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "batches", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
            ],
            unique_index: Some("idx_alert"),
            unique_columns: vec![
                "alert_name",
                "custom_desc",
                "monitor_metrics",
                "alarm_threshold",
                "forsearch",
                "severity",
            ],
        },
        TableDef {
            name: TABLE_RULE_TARGET,
            columns: vec![
                ColumnDef { name: "id", sql_type: "bigint", nullable: false, primary_key: true, auto_increment: true },
                ColumnDef { name: "rule_id", sql_type: "bigint", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "ip", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "uuid", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
            ],
            unique_index: Some("idx_rule_ip"),
            unique_columns: vec!["rule_id", "ip", "uuid"],
        },
        TableDef {
            name: TABLE_ALERT,
            columns: vec![
                ColumnDef { name: "id", sql_type: "bigint", nullable: false, primary_key: true, auto_increment: true },
                ColumnDef { name: "alert_name", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "group_id", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "ip", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "alert_level", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "summary", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "metric", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "description", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "alert_time", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "alert_end_time", sql_type: "varchar(100)", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "confirm_time", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "complete_time", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
                ColumnDef { name: "handle_state", sql_type: "longtext", nullable: true, primary_key: false, auto_increment: false },
            ],
            unique_index: Some("idx_alerts"),
            unique_columns: vec!["alert_name", "group_id", "ip", "alert_end_time"],
        },
    ]
}

/// 依据 TableDef 渲染 `CREATE TABLE` 语句。
pub fn create_table_sql(def: &TableDef) -> String {
    let mut cols = Vec::new();
    for c in &def.columns {
        let mut line = format!("  {} {}", c.name, c.sql_type);
        if c.nullable {
            line.push_str(" NULL");
        } else {
            line.push_str(" NOT NULL");
        }
        if c.auto_increment {
            line.push_str(" AUTO_INCREMENT");
        }
        cols.push(line);
    }
    if let Some(idx) = def.unique_index {
        cols.push(format!(
            "  PRIMARY KEY (id), UNIQUE KEY {} ({})",
            idx,
            def.unique_columns.join(",")
        ));
    } else {
        cols.push("  PRIMARY KEY (id)".to_string());
    }
    format!("CREATE TABLE IF NOT EXISTS `{}` (\n{}\n)", def.name, cols.join(",\n"))
}

/// 返回 AutoMigrate 对应的建表语句列表。
pub fn auto_migrate_sql() -> Vec<String> {
    tables().iter().map(create_table_sql).collect()
}
