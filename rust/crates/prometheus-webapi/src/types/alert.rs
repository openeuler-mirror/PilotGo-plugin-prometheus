//! `web/src/types/alert.ts`：告警行接口。
//!
//! 前端接口字段：id/ip/alertName/level/alertTime/alertEndTime/handleState/summary/description。
//! 复用 `prometheus-model` 的 [`prometheus_model::web_alert::WebAlert`] 并补充前端判断逻辑。

use prometheus_model::web_alert::WebAlert;

/// 前端告警类型别名（原 `interface Alert`）。
pub type Alert = WebAlert;

/// 将后端告警 JSON 序列解析为前端告警列表。
pub fn parse_alert_list(json: &str) -> Result<Vec<Alert>, serde_json::Error> {
    serde_json::from_str(json)
}

/// 告警级别标签样式（前端 el-tag 类型）。
pub fn level_tag_type(level: &str) -> &'static str {
    match level {
