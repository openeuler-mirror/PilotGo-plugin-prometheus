//! 图表组件核心逻辑（对应 `web/src/components/MyEcharts.vue`）。
//!
//! 组件 props：query / timeChange / startTime / endTime / isNewTime；
//! 数据流程：按 `item.range` 选择 `getPromeCurrent` 或 `getPromeRange`，
//! 然后按 `item.type`（value/gauge/table/line）分别渲染。

use serde_json::Value;

use prometheus_model::web_chart::{ChartPanel, ChartQuery};
use prometheus_model::web_api::{HttpMethod, RequestConfig};

use crate::api::request::build_request;
use crate::components::mycharts_line::{build_series_for_query, tooltip_width};
use crate::components::mycharts_value::{
    build_table_rows, convert_table_cell, set_gauge_type, set_value_type,
};
use crate::utils::chart_data::filter_prom;

/// MyEcharts 组件 props。
#[derive(Debug, Clone)]
pub struct MyEchartsProps {
    pub query: ChartQuery,
    pub time_change: f64,
    pub start_time: i64,
