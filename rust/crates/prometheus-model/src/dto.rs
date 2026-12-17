//! 前后端交互 DTO。
//!
//! 对应：
//! - `server/httphandler/alerthandler.go` 查询参数与更新状态请求体
//! - `server/httphandler/runresult.go` 批量命令请求体
//! - `server/httphandler/rulehandler.go` 指标/级别响应结构
//! - 前端 `SearchItem` 等辅助结构

use serde::{Deserialize, Serialize};

/// 告警列表查询参数（对应 `QuerySearchAlerts` 从 gin Context 读取的各字段）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlertSearchQuery {
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub level: String,
    #[serde(rename = "handleState", default)]
    pub handle_state: String,
    #[serde(default)]
    pub state: String,
    #[serde(rename = "alertStart", default)]
    pub alert_start: String,
    #[serde(rename = "alertEnd", default)]
    pub alert_end: String,
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub paged: String,
    #[serde(default)]
    pub page: Option<i32>,
    #[serde(default)]
    pub size: Option<i32>,
}

impl AlertSearchQuery {
    /// search 参数是否等于 "true"（原 `searchArgs == "true"`）。
    pub fn is_searching(&self) -> bool {
        self.search == "true"
    }

    /// paged 参数是否等于 "false"（原 `Ifpage == "false"`）。
    pub fn is_not_paged(&self) -> bool {
        self.paged == "false"
    }
}

/// 处理状态批量更新请求体（原 `UpdateHandleState` 匿名 struct）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateStateBody {
    #[serde(default)]
    pub ids: Vec<i32>,
    #[serde(default)]
    pub state: String,
}

/// 远程安装/卸载 exporter 请求体（原 `RunCommand` 匿名 struct）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RunCommandBody {
    #[serde(rename = "uuids", default)]
    pub machine_uuids: Vec<String>,
}

/// 指标与级别响应（原 `GetMonitorMetricsAndAlertLevel` 匿名 struct）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleMetricsData {
    #[serde(default)]
    pub metrics: Vec<String>,
    #[serde(rename = "ruleLevel", default)]
    pub rule_level: Vec<String>,
    #[serde(rename = "alertState", default)]
    pub alert_state: Vec<String>,
    #[serde(rename = "alertLevel", default)]
    pub alert_level: Vec<String>,
}

/// 前端自动补全项（`level/value`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SearchItem {
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub value: String,
}

impl SearchItem {
    /// 构造补全项。
    pub fn new(label: &str) -> Self {
        Self {
            level: label.to_string(),
            value: label.to_string(),
        }
    }
}
