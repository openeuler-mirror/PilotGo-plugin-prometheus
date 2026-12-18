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
    pub fn is_firing(&self) -> bool {
        self.alert_end_time.is_empty()
    }

    /// 是否已处理（handleState === "已完成"）。
    pub fn is_completed(&self) -> bool {
        self.handle_state == "已完成"
    }

    /// 告警状态文案：活跃 / 待处理 / 已处理。
    pub fn alert_state_label(&self) -> &'static str {
        if self.is_firing() {
            "活跃"
        } else if self.is_completed() {
            "已处理"
        } else {
            "待处理"
        }
    }

    /// 是否禁止「已完成」操作（`alertEndTime == "" || handleState === "已完成"`）。
    pub fn blocks_finish(&self) -> bool {
        self.is_firing() || self.is_completed()
    }

    /// 是否禁止「已确认」操作（handleState 为 已确认/已完成）。
    pub fn blocks_confirm(&self) -> bool {
        self.handle_state == "已确认" || self.handle_state == "已完成"
    }
}
