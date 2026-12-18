//! 配置访问便捷方法。
//!
//! 对应 Go 代码中频繁出现的 `config.Config().HttpServer.Addr`、
//! `config.Config().PrometheusServer.Addr`、`config.Config().Etcd.*`。

use crate::server_config::ServerConfig;

impl ServerConfig {
    /// Prometheus 地址（原 `Config().PrometheusServer.Addr`）。
    pub fn prometheus_addr(&self) -> &str {
        &self.prometheus_server.addr
    }

    /// 插件 HTTP 监听地址（原 `Config().HttpServer.Addr`）。
    pub fn http_addr(&self) -> &str {
        &self.http_server.addr
    }

    /// 日志级别（原 `Config().Logopts.Level`）。
    pub fn log_level(&self) -> &str {
        self.logopts.filter_level()
    }

    /// 构造 Prometheus 基础 URL。
