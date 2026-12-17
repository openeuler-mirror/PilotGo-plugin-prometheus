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
