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
    pub fn watch_table_data(&mut self, new_data: Vec<Value>) {
        self.table_data = new_data;
    }

    /// 监听 columnList 变化（原 `watch(() => props.columnList)`）。
    pub fn watch_column_list(&mut self, new_columns: Vec<TableColumn>) {
        self.column_list = new_columns;
    }

    /// 按列定义提取某行的展示值。
    pub fn cell_text(&self, row: &Value, column: &TableColumn) -> String {
        match row.get(&column.prop) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => String::new(),
        }
    }

    /// 渲染全部单元格为二维文本。
    pub fn render_rows(&self) -> Vec<Vec<String>> {
        self.table_data
            .iter()
            .map(|row| {
                self.column_list
                    .iter()
                    .map(|c| self.cell_text(row, c))
                    .collect()
            })
            .collect()
    }
}
