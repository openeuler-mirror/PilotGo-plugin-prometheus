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
