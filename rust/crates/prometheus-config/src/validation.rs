//! 配置校验。
//!
//! 启动阶段检查地址格式、端口范围与数据库配置完整性，避免运行期才暴露错误。

use prometheus_common::{AppError, Result};

use crate::server_config::ServerConfig;

/// 校验配置项。
pub fn validate_config(cfg: &ServerConfig) -> Result<()> {
    validate_host_port(&cfg.prometheus_server.addr, "prometheus_server.addr")?;
    validate_host_port(&cfg.http_server.addr, "http_server.addr")?;
    if cfg.mysql.port <= 0 || cfg.mysql.port > 65535 {
        return Err(AppError::biz(format!(
            "mysql.port invalid: {}",
            cfg.mysql.port
        )));
    }
    if cfg.mysql.data_base.is_empty() {
        return Err(AppError::biz("mysql.database is empty"));
    }
    Ok(())
}

