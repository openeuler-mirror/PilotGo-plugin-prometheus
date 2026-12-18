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
