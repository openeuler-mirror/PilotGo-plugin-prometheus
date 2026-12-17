//! 通用表格组件基础逻辑（对应 `web/src/components/PmTable.vue` 的状态与数据获取）。
//!
//! 负责分页（page: total/currentPage/pageSize）、模糊搜索（all_hosts / keyWord）、
//! 全量数据加载（getAllData）以及搜索参数组织。

use std::collections::HashMap;

use serde_json::Value;

use crate::components::pmtable_selection::SelectionState;

/// 表格行（原 `interface Idata { id: number; [propName: string]: any }`）。
#[derive(Debug, Clone, Default)]
pub struct TableRow {
    pub id: i64,
    pub ip: String,
    pub raw: Value,
}

impl TableRow {
    /// 从 JSON 值构造。
    pub fn from_value(v: &Value) -> Self {
        Self {
            id: v.get("id").and_then(|id| id.as_i64()).unwrap_or(0),
            ip: v
