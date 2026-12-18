//! prometheus-db 单元测试。

use crate::ddl::{create_database_sql, table_names};
use crate::schema::{auto_migrate_sql, create_table_sql, tables};
use crate::sql_builder::{
    build_alert_where_clauses, render_where, WhereClause, SqlOp,
};
use prometheus_model::AlertTime;

#[test]
fn test_tables_definition() {
    let defs = tables();
    assert_eq!(defs.len(), 4);
    assert_eq!(table_names().len(), 4);
    let stmts = auto_migrate_sql();
    assert_eq!(stmts.len(), 4);
    assert!(stmts[0].contains("prometheus_target"));
}

#[test]
fn test_unique_index_render() {
    let defs = tables();
    let alert = defs.iter().find(|d| d.name == "alert").unwrap();
    let sql = create_table_sql(alert);
    assert!(sql.contains("UNIQUE KEY idx_alerts"));
    assert!(sql.contains("alert_end_time"));
}

#[test]
fn test_create_database_sql() {
    let sql = create_database_sql("prometheus");
    assert_eq!(
        sql,
        "CREATE DATABASE IF NOT EXISTS prometheus DEFAULT CHARSET utf8 COLLATE utf8_general_ci"
    );
