//! Prometheus `/api/v1/alerts` 响应模型。
//!
//! 对应 `server/model/alert.go` 的 `AlertsResponse` 与 `AlertResponse`。

use serde::{Deserialize, Serialize};

/// 告警标签。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertLabels {
    #[serde(rename = "alertname", default)]
    pub alert_name: String,
    #[serde(rename = "group", default)]
    pub group: String,
    #[serde(rename = "userName", default)]
    pub user_name: String,
    #[serde(rename = "departmentName", default)]
    pub department_name: String,
    #[serde(rename = "instance", default)]
    pub instance: String,
    #[serde(rename = "job", default)]
