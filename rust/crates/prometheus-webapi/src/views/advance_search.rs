//! 高级搜索表单（对应 `web/src/views/advanceSearch/index.vue`）。
//!
//! 表单字段：ip / state / alertName / handleState / level / alertStart / alertEnd / search；
//! 时间控件转为 JSON 字符串 `{\"start\":\"<ms>\",\"end\":\"<ms>\"}`；
//! 重置会调用 alertStore.$reset()。

use serde::{Deserialize, Serialize};

use crate::store::alert::AlertStore;

/// 高级搜索表单（原 `form` reactive）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvanceSearchForm {
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub state: String,
    #[serde(rename = "alertName", default)]
    pub alert_name: String,
    #[serde(rename = "handleState", default)]
    pub handle_state: String,
    #[serde(default)]
    pub level: String,
    #[serde(rename = "alertStart", default)]
    pub alert_start: String,
    #[serde(rename = "alertEnd", default)]
    pub alert_end: String,
    #[serde(default = "default_search")]
    pub search: bool,
}

fn default_search() -> bool {
    true
}

impl Default for AdvanceSearchForm {
    fn default() -> Self {
        Self {
            ip: String::new(),
            state: String::new(),
            alert_name: String::new(),
            handle_state: String::new(),
            level: String::new(),
            alert_start: String::new(),
            alert_end: String::new(),
            search: true,
        }
    }
}

impl AdvanceSearchForm {
    /// 处理时间范围变化（原 `handleStart` / `handleEnd`）。
    ///
    /// 返回 `{"start":"<millis>","end":"<millis>"}`。
    pub fn time_range_to_json(start_ms: i64, end_ms: i64) -> String {
        format!("{{\"start\":\"{}\",\"end\":\"{}\"}}", start_ms, end_ms)
    }

    /// 设置告警开始时间（原 `handleStart`）。
    pub fn handle_start(&mut self, start_ms: i64, end_ms: i64) {
        self.alert_start = Self::time_range_to_json(start_ms, end_ms);
    }

    /// 设置告警结束时间（原 `handleEnd`）。
    pub fn handle_end(&mut self, start_ms: i64, end_ms: i64) {
        self.alert_end = Self::time_range_to_json(start_ms, end_ms);
    }

    /// 重置表单（原 `onReset`）。
    pub fn reset(&mut self, alert_store: &AlertStore) {
        self.ip.clear();
        self.alert_name.clear();
        self.handle_state.clear();
        self.level.clear();
        self.state.clear();
        self.alert_start.clear();
        self.alert_end.clear();
        alert_store.reset();
    }

    /// 同步 alertStore 的 state（原 `watch(() => alertStore().alert_state)`）。
    pub fn sync_state_from_store(&mut self, alert_store: &AlertStore) {
        self.state = alert_store.alert_state();
    }

    /// 转为查询参数 JSON。
    pub fn to_search_params(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

/// 构造级别/状态下拉选项（原 `levels` / `states` 构造）。
pub fn build_search_items(values: &[String]) -> Vec<prometheus_model::dto::SearchItem> {
    values
        .iter()
        .map(|v| prometheus_model::dto::SearchItem::new(v))
        .collect()
}
