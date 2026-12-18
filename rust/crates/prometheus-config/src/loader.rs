//! 配置文件读取与 YAML 解析。
//!
//! 对应 `server/config/config.go` 的 `readConfig`：读取 `config_file`（`./config.yml`）
//! 并反序列化为 [`ServerConfig`]。

use std::path::Path;

use prometheus_common::{AppError, Result};

use crate::server_config::ServerConfig;

/// 默认配置文件路径（原 `const config_file = "./config.yml"`）。
pub const CONFIG_FILE: &str = "./config.yml";

/// 从文件路径读取并解析配置（原 `readConfig`）。
pub fn read_config(file_path: &str) -> Result<ServerConfig> {
    let raw_bytes = std::fs::read(file_path).map_err(|e| {
