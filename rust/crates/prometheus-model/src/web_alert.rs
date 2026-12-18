//! 前端告警模型。
//!
//! 对应 `web/src/types/alert.ts` 的 `interface Alert`。

use serde::{Deserialize, Serialize};

/// 前端告警列表行（原 `Alert` 接口）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebAlert {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub ip: String,
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    #[serde(default)]
    pub level: String,
    #[serde(rename = "alertTime", default)]
    pub alert_time: String,
    #[serde(rename = "alertEndTime", default)]
    pub alert_end_time: String,
    #[serde(rename = "handleState", default)]
    pub handle_state: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub description: String,
}

impl WebAlert {
    /// 是否活跃（alertEndTime 为空，对应 `alertList.vue` 的 success tag）。
