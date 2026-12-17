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
