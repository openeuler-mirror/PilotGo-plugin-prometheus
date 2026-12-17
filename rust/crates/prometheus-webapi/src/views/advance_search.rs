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
