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
