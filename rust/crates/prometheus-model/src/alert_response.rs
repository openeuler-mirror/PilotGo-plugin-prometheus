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
    pub job: String,
    #[serde(rename = "severity", default)]
    pub severity: String,
    #[serde(rename = "metric", default)]
    pub metric: String,
}

/// 告警注解。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertAnnotations {
    #[serde(rename = "description", default)]
    pub description: String,
    #[serde(rename = "summary", default)]
    pub summary: String,
}

/// 单条 Prometheus 告警（原 `model.AlertResponse`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertResponse {
    #[serde(default)]
    pub labels: AlertLabels,
    #[serde(default)]
    pub annotations: AlertAnnotations,
    #[serde(default)]
    pub state: String,
    #[serde(rename = "activeAt", default)]
    pub active_at: String,
    #[serde(default)]
    pub value: String,
}

impl AlertResponse {
    /// 是否处于 firing 状态。
    pub fn is_firing(&self) -> bool {
        self.state == "firing"
    }

    /// 提取 instance 中冒号前的 IP。
    pub fn instance_ip(&self) -> String {
        self.labels
            .instance
            .split(':')
            .next()
            .unwrap_or("")
            .to_string()
    }
}

/// 响应 data 段（原匿名 struct `Data`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlertsData {
    #[serde(default)]
    pub alerts: Vec<AlertResponse>,
}

/// `/api/v1/alerts` 顶层响应（原 `model.AlertsResponse`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlertsResponse {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub data: AlertsData,
}

impl AlertsResponse {
    /// 状态是否为 success。
    pub fn is_success(&self) -> bool {
        self.status == "success"
    }

    /// 过滤出 firing 的告警。
    pub fn firing_alerts(&self) -> Vec<AlertResponse> {
        self.data
            .alerts
            .iter()
            .filter(|a| a.is_firing())
            .cloned()
            .collect()
    }
}
