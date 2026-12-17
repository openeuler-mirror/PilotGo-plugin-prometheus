//! 配置结构体定义。
//!
//! 对应 `server/config/config.go` 中的 `PrometheusServer` / `HttpServer` /
//! `MysqlDBInfo` / `Etcd` / `ServerConfig`。

use serde::{Deserialize, Serialize};

/// Prometheus 服务地址（原 `PrometheusServer`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrometheusServer {
    /// 形如 `127.0.0.1:9090`。
    #[serde(default)]
    pub addr: String,
}

/// 插件 HTTP 服务地址（原 `HttpServer`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HttpServer {
    /// 形如 `0.0.0.0:8090`。
    #[serde(default)]
    pub addr: String,
}

/// MySQL 连接信息（原 `MysqlDBInfo`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MysqlDBInfo {
    #[serde(rename = "host", default)]
    pub host_name: String,
    #[serde(default)]
    pub port: i32,
    #[serde(rename = "user", default)]
    pub user_name: String,
    #[serde(default)]
    pub password: String,
    #[serde(rename = "database", default)]
    pub data_base: String,
}

/// Etcd 注册信息（原 `Etcd`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Etcd {
    #[serde(default)]
    pub endpoints: Vec<String>,
    #[serde(rename = "service_name", default)]
    pub servive_name: String,
    #[serde(default)]
    pub version: String,
    #[serde(rename = "dialTimeout", default)]
    pub dial_timeout: i64,
    #[serde(rename = "menu_name", default)]
    pub menu_name: String,
    #[serde(default)]
    pub icon: String,
}

/// 服务端总配置（原 `ServerConfig`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(rename = "prometheus_server", default)]
    pub prometheus_server: PrometheusServer,
    #[serde(rename = "http_server", default)]
    pub http_server: HttpServer,
    #[serde(rename = "log", default)]
    pub logopts: crate::log_opts::LogOpts,
    #[serde(rename = "mysql", default)]
    pub mysql: MysqlDBInfo,
    #[serde(rename = "etcd", default)]
    pub etcd: Etcd,
}
