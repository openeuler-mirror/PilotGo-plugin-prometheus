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
        tracing::error!("open {} failed! err = {}", file_path, e);
        AppError::Biz(format!("open {} failed! err = {}", file_path, e))
    })?;
    parse_config_bytes(&raw_bytes)
}

/// 从 YAML 字节解析配置（原 `yaml.Unmarshal`）。
pub fn parse_config_bytes(raw_bytes: &[u8]) -> Result<ServerConfig> {
    match serde_yaml::from_slice::<ServerConfig>(raw_bytes) {
        Ok(cfg) => Ok(cfg),
        Err(e) => {
            tracing::error!("yaml Unmarshal failed: {}", e);
            Err(AppError::Yaml(e))
        }
    }
}

/// 从 YAML 字符串解析配置。
pub fn parse_config_str(text: &str) -> Result<ServerConfig> {
    parse_config_bytes(text.as_bytes())
}

/// 读取配置并做缺省值填充与校验。
pub fn load_with_defaults(file_path: &str) -> Result<ServerConfig> {
    let mut cfg = read_config(file_path)?;
    cfg.apply_defaults();
    cfg.validate()?;
    Ok(cfg)
}

/// 判断配置文件是否存在。
pub fn config_file_exists(file_path: &str) -> bool {
    Path::new(file_path).exists()
}
