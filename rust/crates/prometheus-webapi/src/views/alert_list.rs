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
}

impl AlertListView {
    /// 创建页面状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 处理勾选（原 `handleSelect`）。
    pub fn handle_select(&mut self, rows: &[WebAlert]) {
        self.unable_confirm.clear();
        self.unable_finish.clear();
        self.checked_ids.clear();
        for item in rows {
            self.checked_ids.push(item.id);
            if item.blocks_finish() {
                self.unable_finish.push(item.clone());
            }
            if item.blocks_confirm() {
                self.unable_confirm.push(item.clone());
            }
        }
        self.checked_count = self.checked_ids.len();
    }

    /// 全选回调（原 `handleAllCheckHost`）。
    pub fn handle_all_check_host(&mut self, checked_rows: &[WebAlert]) {
        self.handle_select(checked_rows);
    }

    /// 构造状态变更请求体（原 `changeAlertState`）。
    pub fn build_state_change_body(&self, state: &str) -> serde_json::Value {
        serde_json::json!({
            "ids": self.checked_ids,
            "state": state
        })
    }

    /// 是否可执行「已确认」（原 `:disabled="unable_confirm.length > 0"`）。
    pub fn can_confirm(&self) -> bool {
        self.unable_confirm.is_empty() && !self.checked_ids.is_empty()
    }

    /// 是否可执行「已完成」（原 `:disabled="unable_finish.length > 0"`）。
    pub fn can_finish(&self) -> bool {
        self.unable_finish.is_empty() && !self.checked_ids.is_empty()
    }

    /// 刷新（原 `handleRefresh`）。
    pub fn refresh(&mut self) {
        self.checked_ids.clear();
        self.checked_count = 0;
    }

    /// 构造从概览跳转的查询参数（原 watch 中 `handleSearch({ state: new_state, search: true })`）。
    pub fn build_state_jump_params(state: &str) -> serde_json::Value {
        serde_json::json!({
            "state": state,
            "search": true
        })
    }

    /// 设置指标下拉选项（原 `getAllMetrics`）。
    pub fn set_metric_options(&mut self, alert_level: Vec<String>, alert_state: Vec<String>) {
        self.levels = alert_level;
        self.states = alert_state;
    }

    /// 处理高级搜索返回结果（原 `handleAdvancedSearch`）。
    pub fn handle_advanced_search(&mut self, params: serde_json::Value) -> serde_json::Value {
        self.dialog_visible = false;
        self.checked_ids.clear();
        params
    }
}
