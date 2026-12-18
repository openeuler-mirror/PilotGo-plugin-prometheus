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

/// MySQL 连接管理器（原 `db.MysqlManager`）。
pub struct MysqlManager {
    pub ip: String,
    pub port: i32,
    pub user_name: String,
    pub pass_word: String,
    pub db_name: String,
    pub db: Arc<Store>,
    pub max_idle_conns: u32,
    pub max_open_conns: u32,
}

impl MysqlManager {
    /// 构造连接管理器实例。
    pub fn new(
        ip: &str,
        port: i32,
        user_name: &str,
        pass_word: &str,
        db_name: &str,
        db: Arc<Store>,
    ) -> Self {
        Self {
            ip: ip.to_string(),
            port,
            user_name: user_name.to_string(),
            pass_word: pass_word.to_string(),
            db_name: db_name.to_string(),
            db,
            max_idle_conns: MYSQL_MAX_IDLE_CONNS,
            max_open_conns: MYSQL_MAX_OPEN_CONNS,
        }
    }

    /// 从配置构造连接串（原 `mysqlInit` 中的 `Url = fmt.Sprintf(...)`）。
    pub fn build_url(&self) -> String {
        format!(
            "{}:{}@({}:{})/{}?charset=utf8mb4&parseTime=true",
            self.user_name, self.pass_word, self.ip, self.port, self.db_name
        )
    }
