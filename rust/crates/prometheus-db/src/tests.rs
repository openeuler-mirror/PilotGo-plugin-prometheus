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
