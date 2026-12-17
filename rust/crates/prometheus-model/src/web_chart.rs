//! 前端监控大屏布局与图表配置模型。
//!
//! 对应 `web/src/store/charts.ts` 的 `layout_option` 数据结构，
//! 以及 `components/index.ts` 中的 `line_opt` / `gauge_opt` / `bar_opt`。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 单条查询语句配置（对应 `sqls` 数组元素）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChartSql {
    #[serde(default)]
    pub sql: String,
    #[serde(default)]
    pub start: Option<i64>,
    #[serde(default)]
    pub end: Option<i64>,
    #[serde(default)]
    pub step: Option<i64>,
    #[serde(rename = "series_name", default)]
    pub series_name: Option<String>,
    #[serde(rename = "columnList", default)]
    pub column_list: Vec<ChartColumn>,
    #[serde(rename = "columnValue", default)]
    pub column_value: Vec<ChartColumnValue>,
}

/// 表格列定义（`{prop, label}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChartColumn {
    #[serde(default)]
    pub prop: String,
    #[serde(default)]
    pub label: String,
}

/// 表格列取值规则（`{prop, value, type}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChartColumnValue {
    #[serde(default)]
    pub prop: String,
    #[serde(default)]
    pub value: String,
    #[serde(rename = "type", default)]
    pub value_type: String,
}

/// 渐变色节点（`{offset, color}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ColorStop {
