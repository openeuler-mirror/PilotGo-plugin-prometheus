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
    pub fn prometheus_base_url(&self) -> String {
        format!("http://{}", self.prometheus_server.addr)
    }

    /// 构造 prometheus alerts 拉取地址。
    pub fn alerts_url(&self) -> String {
        format!("http://{}/api/v1/alerts", self.prometheus_server.addr)
    }

    /// 构造目标服务发现 URL。
    pub fn target_url(&self) -> String {
        format!("http://{}/plugin/prometheus/api/target", self.http_server.addr)
    }

    /// MySQL 配置引用。
    pub fn mysql_conf(&self) -> &crate::server_config::MysqlDBInfo {
        &self.mysql
    }

    /// Etcd endpoints。
    pub fn etcd_endpoints(&self) -> &[String] {
        &self.etcd.endpoints
    }
}
