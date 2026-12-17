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
}

impl RuleListView {
    /// 创建页面状态。
    pub fn new() -> Self {
        Self::default()
    }

    /// 打开新增弹窗（原 `handleAdd`）。
    pub fn handle_add(&mut self) {
        self.title = "新增告警规则".to_string();
        self.show_dialog = true;
        self.is_update = false;
    }

    /// 打开编辑弹窗（原 `handleUpdate`）。
    pub fn handle_update(&mut self, row: Rule) {
        self.title = "编辑告警规则".to_string();
        self.show_dialog = true;
        self.is_update = true;
        self.selected_edit_row = Some(row);
    }

    /// 关闭弹窗（原 `closeDialog`）。
    pub fn close_dialog(&mut self) {
        self.show_dialog = false;
        self.title.clear();
        self.selected_edit_row = None;
        self.is_update = false;
    }

    /// 构造删除请求参数（原 `handleDelete`）。
    pub fn build_delete_params(&self, row: &Rule) -> Option<serde_json::Value> {
        if row.id == 0 {
            return None;
        }
        Some(serde_json::json!({ "id": row.id }))
    }

    /// 自动补全搜索（原 `handleSearch`）。
    pub fn handle_search_params(&self, value_value: &str, level_key: &str) -> serde_json::Value {
        let search_word = if level_key == value_value { level_key } else { "" };
        serde_json::json!({ "search": search_word })
    }

    /// 回车搜索（原 `searchInputKey`）。
    pub fn search_input_key_params(&self, level_key: &str) -> serde_json::Value {
        serde_json::json!({ "search": level_key })
    }

    /// 刷新状态（原 `handleRefresh`）。
    pub fn refresh(&mut self, is_first_page: bool) -> bool {
        self.search_level.clear();
        is_first_page
    }

    /// 设置规则级别选项（原 `getAllMetrics`）。
    pub fn set_levels(&mut self, levels: Vec<String>) {
        self.levels = levels;
    }

    /// 阈值展示文本（原表格列中按指标拼接单位）。
    pub fn threshold_display(metrics: &str, threshold: &str) -> String {
        match metrics {
            "cpu使用率" | "内存使用率" | "磁盘容量" => format!("{}%", threshold),
            "网络流入" | "网络流出" => format!("{}KB", threshold),
            "TCP连接数" => format!("{}个", threshold),
            _ => threshold.to_string(),
        }
    }

    /// 持续触发时间显示（原 `row.duration + "s"`）。
    pub fn duration_display(duration: &str) -> String {
        format!("{}s", duration)
    }
}
