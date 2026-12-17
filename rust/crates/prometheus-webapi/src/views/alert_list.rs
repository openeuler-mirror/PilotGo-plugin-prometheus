//! 告警管理页面逻辑（对应 `web/src/views/alertList.vue`）。
//!
//! 行为：
//! - 选择行后收集 `checkedIds`，并按状态计算 `unable_confirm` / `unable_finish`；
//! - 状态变更下拉：仅当无禁用项时可用；
//! - 从概览跳转携带 `alertState` 时以 `{state, search: true}` 触发搜索。

use prometheus_model::web_alert::WebAlert;

/// 告警列表页面状态。
#[derive(Debug, Clone, Default)]
pub struct AlertListView {
    pub checked_ids: Vec<i32>,
    pub unable_confirm: Vec<WebAlert>,
    pub unable_finish: Vec<WebAlert>,
    pub checked_count: usize,
    pub dialog_visible: bool,
    pub levels: Vec<String>,
    pub states: Vec<String>,
