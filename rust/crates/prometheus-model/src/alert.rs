//! 告警数据库模型。
//!
//! 对应 `server/model/alert.go` 的 `Alert` 与 `AlertTime`。
//! 表 `alert` 的联合唯一索引 `idx_alerts` 由 alert_name / group_id / ip / alert_end_time 组成。

use serde::{Deserialize, Serialize};

/// 告警记录（原 `model.Alert`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Alert {
    #[serde(rename = "id", default)]
    pub id: i32,
    /// 告警名称（uniqueIndex:idx_alerts, length:100）。
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    /// 分组 id，对应规则 alertLabel（uniqueIndex:idx_alerts, length:100）。
    #[serde(rename = "groupId", default)]
    pub group_id: String,
    /// 机器 IP（uniqueIndex:idx_alerts, length:100）。
    #[serde(rename = "ip", default)]
    pub ip: String,
    /// 告警级别（json: level）。
    #[serde(rename = "level", default)]
    pub alert_level: String,
    /// 告警摘要。
    #[serde(rename = "summary", default)]
    pub summary: String,
    /// 监控指标。
    #[serde(rename = "metric", default)]
    pub metric: String,
    /// 告警描述。
    #[serde(rename = "description", default)]
    pub description: String,
    /// 告警开始时间（上海时间字符串）。
    #[serde(rename = "alertTime", default)]
    pub alert_time: String,
    /// 告警结束时间（空字符串表示活跃）。
    #[serde(rename = "alertEndTime", default)]
    pub alert_end_time: String,
    /// 确认时间。
    #[serde(rename = "confirmTime", default)]
    pub confirm_time: String,
    /// 完成时间。
    #[serde(rename = "completeTime", default)]
    pub complete_time: String,
    /// 处理状态：待确认 / 已确认 / 已完成。
    #[serde(rename = "handleState", default)]
    pub handle_state: String,
}

impl Alert {
    /// 是否仍处于活跃状态（alert_end_time 为空）。
    pub fn is_firing(&self) -> bool {
        self.alert_end_time.is_empty()
    }

    /// 是否已完成处理。
    pub fn is_completed(&self) -> bool {
        self.handle_state == "已完成"
    }
}

/// 告警时间范围（原 `model.AlertTime`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlertTime {
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
}

impl AlertTime {
    /// 起止时间是否均已填写。
    pub fn is_complete(&self) -> bool {
        !self.start.is_empty() && !self.end.is_empty()
    }

    /// 构造时间范围。
    pub fn new(start: &str, end: &str) -> Self {
        Self {
            start: start.to_string(),
            end: end.to_string(),
        }
    }
}
