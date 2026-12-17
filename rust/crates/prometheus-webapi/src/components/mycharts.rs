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
    pub end_time: i64,
    pub is_new_time: bool,
}

impl Default for MyEchartsProps {
    fn default() -> Self {
        Self {
            query: ChartQuery::default(),
            time_change: 0.0,
            start_time: 0,
            end_time: 0,
            is_new_time: false,
        }
    }
}

impl MyEchartsProps {
    /// 从大屏面板构造。
    pub fn from_panel(panel: &ChartPanel) -> Self {
        Self {
            query: panel.query.clone(),
            ..Default::default()
        }
    }
}

/// 数值类组件状态。
#[derive(Debug, Clone)]
pub struct MyEcharts {
    pub props: MyEchartsProps,
    pub char_value: String,
    pub char_value_unit: String,
    pub table_data: Vec<Value>,
    pub series_count: usize,
    pub search_step: i64,
    pub mac_ip: String,
}

impl Default for MyEcharts {
    fn default() -> Self {
        Self {
            props: MyEchartsProps::default(),
            char_value: "0.00".to_string(),
            char_value_unit: String::new(),
            table_data: Vec::new(),
            series_count: 0,
            search_step: 15,
            mac_ip: String::new(),
        }
    }
}

impl MyEcharts {
    /// 计算区间查询步长（原 `getPromeData` 中 `search_step` 逻辑）。
    pub fn compute_search_step(&self) -> i64 {
        let new_step = (self.props.end_time - self.props.start_time) / 10000;
        if new_step > 15 {
            new_step
        } else {
            15
        }
    }

    /// 将 `{macIp}` 占位符替换为当前主机地址。
    pub fn render_sql(sql: &str, query_ip: &str) -> String {
        sql.replace("{macIp}", query_ip)
    }

    /// 构造区间查询请求（原 `getPromeData` 中 `getPromeRange` 调用）。
    pub fn range_request(&mut self, sql: &str, query_ip: &str) -> RequestConfig {
        self.search_step = self.compute_search_step();
        let params = serde_json::json!({
            "query": Self::render_sql(sql, query_ip),
            "start": self.props.start_time,
            "end": self.props.end_time,
            "step": self.search_step,
        });
        build_request(
            "/plugin/prometheus/api/query_range",
            HttpMethod::Get,
            Some(params),
            None,
        )
    }

    /// 构造瞬时查询请求（原 `getPromeData` 中 `getPromeCurrent` 调用）。
    pub fn current_request(&self, sql: &str, query_ip: &str) -> RequestConfig {
        let params = serde_json::json!({
            "query": Self::render_sql(sql, query_ip)
        });
        build_request(
            "/plugin/prometheus/api/query",
            HttpMethod::Get,
            Some(params),
            None,
        )
    }

    /// 过滤基础数据类型并分派（原 `filterCurrentData`）。
    pub fn filter_current_data(&mut self, result: &Value) {
        if result.as_array().map(|a| a.is_empty()).unwrap_or(true) {
            return;
        }
        match self.props.query.chart_type.as_str() {
            "value" => {
                if let Some(first) = result.as_array().and_then(|a| a.first()) {
                    let v = set_value_type(&self.props.query.target, self.props.query.float, first);
                    self.char_value = v;
                    self.char_value_unit = self.props.query.unit.clone();
                }
            }
            "gauge" => {
                if let Some(first) = result.as_array().and_then(|a| a.first()) {
                    let (value, _fmt) = set_gauge_type(
                        &self.props.query.target,
                        self.props.query.float,
                        &self.props.query.unit,
                        first,
                    );
                    self.char_value = value;
                }
            }
            "table" => {
                if let Some(arr) = result.as_array() {
                    let nested = crate::utils::chart_data::nested_array(arr);
                    let rows: Vec<Value> = nested.iter().map(|v| Value::Array(v.clone())).collect();
                    self.table_data = build_table_rows(&rows);
                }
            }
            _ => {}
        }
    }

    /// 解析界面需要的单值。
    pub fn value_text(&self) -> String {
        self.char_value.clone()
    }

    /// 构建折线图 series 列表（原 `set_line_type` 核心）。
    pub fn build_line_series(&self, line_arr: &[Value]) -> Vec<String> {
        let mut names = Vec::new();
        for (idx, line) in line_arr.iter().enumerate() {
            let list = build_series_for_query(&self.props.query, idx, line);
            for s in list {
                names.push(s.name);
            }
        }
        names
    }

    /// 计算当前 tooltip 宽度。
    pub fn tip_width(&self) -> usize {
        tooltip_width(self.series_count)
    }

    /// 解析过滤后的响应（原 `filterProm(res) && filterProm(res)` 的等价逻辑）。
    pub fn parse_filtered_response(response: &Value) -> Value {
        filter_prom(response)
    }

    /// 单表格单元格转换（转发到 `mycharts_value`）。
    pub fn table_cell(item: &Value, value_expr: &str, value_type: &str) -> Value {
        convert_table_cell(item, value_expr, value_type)
    }
}
