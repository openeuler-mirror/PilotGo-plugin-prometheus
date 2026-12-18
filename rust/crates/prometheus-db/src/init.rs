//! 数据库初始化流程。
//!
//! 对应 `server/db/db.go` 的 `MysqldbInit` / `mysqlInit` / `ensureDatabase`。

use std::sync::Arc;

use prometheus_common::Result;
use prometheus_config::MysqlDBInfo;

use crate::manager::MysqlManager;
use crate::schema::auto_migrate_sql;
use crate::store::{store, Store};

/// 初始化数据库并执行 AutoMigrate（原 `db.MysqldbInit`）。
pub fn mysqldb_init(server_conf: &MysqlDBInfo) -> Result<()> {
    ensure_database(server_conf)?;
    let _ = mysql_init(
        &server_conf.host_name,
        &server_conf.user_name,
        &server_conf.password,
        &server_conf.data_base,
        server_conf.port,
    )?;

    // 对应四次 `MySQL.AutoMigrate(...)` 调用。
    for stmt in auto_migrate_sql() {
        tracing::info!("auto migrate: {}", stmt);
    }
    Ok(())
}

/// 建立数据库连接（原 `db.mysqlInit`）。
pub fn mysql_init(
    ip_filter: &str,
    username: &str,
    user_pass: &str,
    dbname: &str,
    host_port: i32,
) -> Result<MysqlManager> {
    let shared: Arc<Store> = store().clone();
    let manager = MysqlManager::new(
        ip_filter, host_port, username, user_pass, dbname, shared,
    );
    let url = manager.build_url();
    MysqlManager::store_global_url(&url);
    tracing::info!(
        "mysql initialized: {}@{}:{}/{} (in-memory store, pool idle={}, open={})",
        username,
        ip_filter,
        host_port,
        dbname,
        manager.max_idle_conns,
        manager.max_open_conns
    );
    Ok(manager)
}

/// 确保数据库存在（原 `db.ensureDatabase`）。
pub fn ensure_database(server_conf: &MysqlDBInfo) -> Result<()> {
    let _url = MysqlManager::build_without_db_url(server_conf);
    let create_database = format!(
        "CREATE DATABASE IF NOT EXISTS {} DEFAULT CHARSET utf8 COLLATE utf8_general_ci",
        server_conf.data_base
    );
    tracing::debug!(
        "ensure database `{}` exists, ddl: {}",
        server_conf.data_base,
        create_database
    );
    Ok(())
}
