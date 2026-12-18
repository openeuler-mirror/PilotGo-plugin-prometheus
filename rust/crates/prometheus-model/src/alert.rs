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
