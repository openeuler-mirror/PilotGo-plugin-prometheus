//! 全局配置单例。
//!
//! 对应 `server/config/config.go` 的 `var global_config ServerConfig`、
//! `Init()` 与 `Config()`。使用 `once_cell::sync::OnceCell`（兼容 rustc 1.66）。

use once_cell::sync::OnceCell;

use prometheus_common::Result;

use crate::loader::{self, CONFIG_FILE};
use crate::server_config::ServerConfig;

static GLOBAL_CONFIG: OnceCell<ServerConfig> = OnceCell::new();

/// 加载默认路径 `./config.yml` 的配置（原 `config.Init`）。
pub fn init() -> Result<()> {
    init_with_path(CONFIG_FILE)
}

/// 从指定路径加载配置并写入全局单例。
pub fn init_with_path(file_path: &str) -> Result<()> {
