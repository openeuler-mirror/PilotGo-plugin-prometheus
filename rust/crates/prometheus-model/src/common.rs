//! 公共模型。
//!
//! 对应 `server/model/common.go` 的 `PrometheusTarget` / `PrometheusObject`，
//! 并重新导出公共分页参数 [`PaginationQ`]。

use serde::{Deserialize, Serialize};

pub use prometheus_common::PaginationQ;

/// Prometheus 监控目标（原 `model.PrometheusTarget`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PrometheusTarget {
    #[serde(rename = "id", default)]
    pub id: u32,
    #[serde(rename = "uuid", default)]
    pub uuid: String,
    #[serde(rename = "targetIp", default)]
    pub target_ip: String,
    #[serde(rename = "port", default)]
    pub port: String,
}

impl PrometheusTarget {
    /// 生成 `ip:port` 地址。
    pub fn addr(&self) -> String {
        format!("{}:{}", self.target_ip, self.port)
    }

    /// 生成 `ip:9100` 地址（规则机器默认 node_exporter 端口）。
    pub fn exporter_addr(&self) -> String {
        format!("{}:9100", self.target_ip)
