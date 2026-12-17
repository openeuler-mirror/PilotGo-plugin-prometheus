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
