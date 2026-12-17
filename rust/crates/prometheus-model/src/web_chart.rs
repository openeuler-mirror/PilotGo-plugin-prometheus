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
    #[serde(default)]
    pub offset: f64,
    #[serde(default)]
    pub color: String,
}

/// 面板查询配置（对应 `query` 对象）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChartQuery {
    #[serde(default)]
    pub sqls: Vec<ChartSql>,
    #[serde(rename = "type", default)]
    pub chart_type: String,
    #[serde(default)]
    pub range: bool,
    #[serde(rename = "isValue", default)]
    pub is_value: bool,
    #[serde(rename = "isChart", default)]
    pub is_chart: bool,
    #[serde(default)]
    pub interval: Option<i64>,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub float: i32,
    #[serde(default)]
    pub min: Option<Value>,
    #[serde(default)]
    pub max: Option<Value>,
    #[serde(default)]
    pub color: Vec<ColorStop>,
}

/// 大屏面板（对应 `layout_option` 数组元素）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChartPanel {
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub w: i32,
    #[serde(default)]
    pub h: i32,
    #[serde(rename = "i", default)]
    pub id: String,
    #[serde(rename = "static", default)]
    pub is_static: bool,
    #[serde(default)]
    pub display: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub query: ChartQuery,
    #[serde(default)]
    pub value: Option<Value>,
}

impl ChartPanel {
    /// 面板是否启用图表渲染。
    pub fn is_chart(&self) -> bool {
        self.query.is_chart
    }

    /// 面板类型：value / gauge / line / table。
    pub fn panel_type(&self) -> &str {
        &self.query.chart_type
    }
}

/// 折线图数据点（`{time, value: [time_text, item_value]}`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LineDataPoint {
    pub time: i64,
    pub value: [String; 2],
}

/// 图表 series（对应 ECharts line_opt.series 项）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LineSeries {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "type", default)]
    pub series_type: String,
    #[serde(default)]
    pub smooth: bool,
    #[serde(rename = "showSymbol", default)]
    pub show_symbol: bool,
    #[serde(default)]
    pub data: Vec<LineDataPoint>,
}

/// 主题色定义（对应 `e_colors`）。
pub const E_COLORS: [&str; 8] = [
    "#2988f1", "#f8b238", "#b477f7", "#00c69e", "#ff79c2", "#40b85b", "#e24d42", "#ba43a9",
];
