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
    }
}

/// Prometheus 服务发现对象 labels（原匿名 struct `{ Group string }`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ObjectLabels {
    #[serde(rename = "group", default)]
    pub group: String,
}

/// http_sd_configs 返回对象（原 `model.PrometheusObject`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PrometheusObject {
    #[serde(rename = "targets", default)]
    pub targets: Vec<String>,
    #[serde(rename = "labels", default)]
    pub labels: ObjectLabels,
}

impl PrometheusObject {
    /// 构造带分组的服务发现对象。
    pub fn with_group(targets: Vec<String>, group: &str) -> Self {
        Self {
            targets,
            labels: ObjectLabels {
                group: group.to_string(),
            },
        }
    }
}
