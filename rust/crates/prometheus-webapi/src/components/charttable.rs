//! 图表内嵌表格组件（对应 `web/src/components/chartTable.vue`）。
//!
//! props：`tableData` 与 `columnList`（`{prop, label}`），
//! 通过 watch 同步 props 变化到内部状态。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 表格列（原 `interface tableItem`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TableColumn {
    pub prop: String,
    pub label: String,
}

/// 表格组件状态。
#[derive(Debug, Clone, Default)]
pub struct ChartTable {
    pub table_data: Vec<Value>,
    pub column_list: Vec<TableColumn>,
}

impl ChartTable {
    /// 创建组件时同步 props（原 `onMounted`）。
    pub fn new(table_data: Vec<Value>, column_list: Vec<TableColumn>) -> Self {
        Self {
            table_data,
            column_list,
        }
    }

    /// 监听 tableData 变化（原 `watch(() => props.tableData)`）。
