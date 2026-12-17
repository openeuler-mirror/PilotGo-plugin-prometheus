//! 告警规则列表页面逻辑（对应 `web/src/views/ruleList.vue`）。
//!
//! 行为：
//! - 新增/编辑弹窗控制；
//! - 删除规则调用 `delConfigRule({id})`；
//! - 自动补全搜索：`handleSearch(value, level_key)` 仅当 `level_key === value.value` 才带搜索词；
//! - 阈值单位展示（% / KB / 个 / 原始值）。

use prometheus_model::rule::Rule;

/// 规则列表页面状态。
#[derive(Debug, Clone, Default)]
pub struct RuleListView {
    pub title: String,
    pub is_update: bool,
    pub show_dialog: bool,
    pub selected_edit_row: Option<Rule>,
    pub search_level: String,
    pub levels: Vec<String>,
