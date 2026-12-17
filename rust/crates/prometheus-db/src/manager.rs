//! MySQL 连接管理器。
//!
//! 对应 `server/db/db.go` 的 `MysqlManager` 与连接池参数：
//! `SetMaxIdleConns(10)` / `SetMaxOpenConns(100)`。

use std::sync::Arc;

use once_cell::sync::Lazy;
use std::sync::RwLock;

use prometheus_config::MysqlDBInfo;

use crate::store::Store;

/// 最大空闲连接数（原 `SetMaxIdleConns(10)`）。
pub const MYSQL_MAX_IDLE_CONNS: u32 = 10;
/// 最大打开连接数（原 `SetMaxOpenConns(100)`）。
pub const MYSQL_MAX_OPEN_CONNS: u32 = 100;

/// 原全局变量 `db.Url`。
pub static MYSQL_URL: Lazy<RwLock<String>> = Lazy::new(|| RwLock::new(String::new()));
