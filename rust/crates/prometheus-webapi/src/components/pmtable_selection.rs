//! 表格选择逻辑（对应 `web/src/components/PmTable.vue` 的
//! `handleRowSelectionChange`、`handleCheckChange`、`toggleSelection`、`toggleRowSelection`）。

use crate::components::pmtable::TableRow;

/// 选择状态。
#[derive(Debug, Clone, Default)]
pub struct SelectionState {
    /// 全选状态下的数据。
    pub checked_rows: Vec<TableRow>,
    /// 当前页选中下的数据。
    pub checked_current_rows: Vec<TableRow>,
    /// 是否全选。
    pub is_check_all: bool,
    /// 是否仅选择当前页。
    pub is_check_current: bool,
    /// 复选框状态。
    pub checked_state: bool,
    /// 选择数量。
    pub checked_count: usize,
}

/// 选择变更事件（原 `emit("handleSelect", rows, type, ...)`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectEvent {
    pub rows: Vec<i64>,
    pub select_type: String,
}

impl SelectionState {
    /// 重置全部选择（原 `handleCheckChange("不选择")` 核心）。
    pub fn reset_all(&mut self) {
        self.checked_rows.clear();
        self.checked_current_rows.clear();
        self.is_check_all = false;
        self.is_check_current = false;
        self.checked_state = false;
        self.checked_count = 0;
    }

    /// 单行复选框变化（原 `handleRowSelectionChange`）。
    pub fn handle_row_selection_change(&mut self, selected: &[TableRow], row: &TableRow) -> SelectEvent {
        let is_selected = selected.iter().any(|r| r.id == row.id);
        if self.is_check_all {
            if is_selected {
                self.checked_rows.push(row.clone());
            } else {
                self.checked_rows.retain(|r| r.id != row.id);
            }
            return SelectEvent {
                rows: self.checked_rows.iter().map(|r| r.id).collect(),
                select_type: "全选".to_string(),
            };
        }
        if self.is_check_current {
            if is_selected {
                self.checked_current_rows.push(row.clone());
            } else {
                self.checked_current_rows.retain(|r| r.id != row.id);
            }
            return SelectEvent {
                rows: self.checked_current_rows.iter().map(|r| r.id).collect(),
                select_type: "全选".to_string(),
            };
        }
        SelectEvent {
            rows: selected.iter().map(|r| r.id).collect(),
            select_type: "单行复选框".to_string(),
        }
    }

    /// 全局选择框处理（原 `handleCheckChange`）。
    pub fn handle_check_change(
        &mut self,
        val: &str,
        table_data: &[TableRow],
        all_hosts: &[TableRow],
    ) -> SelectEvent {
        self.checked_count = 0;
        self.checked_rows.clear();
        match val {
            "不选择" => {
                self.reset_all();
                SelectEvent {
                    rows: Vec::new(),
                    select_type: "不选择".to_string(),
                }
            }
            "选择当前页" => {
                self.is_check_current = true;
                self.is_check_all = false;
                self.checked_state = true;
                for item in table_data {
                    if !self.checked_current_rows.iter().any(|r| r.id == item.id) {
                        self.checked_current_rows.push(item.clone());
                    }
                }
                SelectEvent {
                    rows: self.checked_current_rows.iter().map(|r| r.id).collect(),
                    select_type: "当前页".to_string(),
                }
            }
            _ => {
                self.checked_current_rows = table_data.to_vec();
                self.is_check_current = false;
                self.is_check_all = true;
                self.checked_state = true;
                self.checked_rows = all_hosts.to_vec();
                SelectEvent {
                    rows: all_hosts.iter().map(|r| r.id).collect(),
                    select_type: "全选".to_string(),
                }
            }
        }
    }

    /// checkbox 状态变化（原 `handleCheckState`）。
    pub fn handle_check_state(
        &mut self,
        state: bool,
        table_data: &[TableRow],
        all_hosts: &[TableRow],
    ) -> SelectEvent {
        if state {
            self.handle_check_change("选择所有", table_data, all_hosts)
        } else {
            self.handle_check_change("不选择", table_data, all_hosts)
        }
    }

    /// 取消某行选择（原 `toggleRowSelection` 中过滤逻辑）。
    pub fn toggle_row_selection(&mut self, row_id: i64, is_check: bool) {
        if !is_check && self.is_check_all {
            self.checked_rows.retain(|r| r.id != row_id);
        }
        if !is_check && self.is_check_current {
            self.checked_current_rows.retain(|r| r.id != row_id);
        }
    }

    /// 变更选中数量（原 `changeCheckedCount`）。
    pub fn change_checked_count(&mut self, count: usize) {
        if count > 0 {
            self.checked_state = true;
            self.checked_count = count;
        } else {
            self.checked_state = false;
        }
    }
}
