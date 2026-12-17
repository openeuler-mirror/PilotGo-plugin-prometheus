//! MyEcharts 折线图数据处理（对应 `web/src/components/MyEcharts.vue` 的
//! `handle_line_data` 与 `set_line_type` 逻辑）。

use prometheus_model::web_chart::{ChartQuery, LineDataPoint, LineSeries};
use serde_json::Value;

use crate::utils::chart_data::handle_byte;
use crate::utils::date_format::format_date;

/// 折线数据点转换（原 `handle_line_data`）。
///
/// `values` 为 Prometheus range 查询的 `[[ts, "value"], ...]` 数组。
pub fn handle_line_data(values: &[Value], target: &str) -> Vec<LineDataPoint> {
    let mut line_data = Vec::new();
    for value_item in values {
        let pair = match value_item.as_array() {
            Some(arr) if arr.len() >= 2 => arr,
            _ => continue,
        };
        let ts = pair[0].as_f64().unwrap_or(0.0);
        let ts_sec = ts as i64;
        let time_text = format_date(ts_sec, "YYYY-MM-DD HH:ii:ss");
        let raw = value_text(&pair[1]);
        let item_value = match target {
            "byte2GB_series" => handle_byte(&raw, 2, "GB"),
            "byte2KB_series" => handle_byte(&raw, 2, "KB"),
            "percent_series" => format!("{:.2}", raw.parse::<f64>().unwrap_or(0.0) * 100.0),
            "speed_series" => format!("{:.2}", raw.parse::<f64>().unwrap_or(0.0)),
            _ => format!("{:.2}", raw.parse::<f64>().unwrap_or(0.0)),
        };
        line_data.push(LineDataPoint {
            time: ts_sec * 1000,
            value: [time_text, item_value],
        });
    }
    line_data
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => "0".to_string(),
    }
}

/// 设备名汉化（原 `set_line_type` 中 switch：dm-0→/、dm-1→swap、sr0→光驱、sd*→硬盘、vd*→磁盘）。
pub fn localize_device_name(device: &str) -> String {
    match device {
        "dm-0" => "/".to_string(),
        "dm-1" => "swap".to_string(),
        "sr0" => "光驱".to_string(),
        other => {
            if other.contains("sd") {
                format!("硬盘{}", other)
            } else if other.contains("vd") {
                format!("磁盘{}", other)
            } else {
                other.to_string()
            }
        }
    }
}

/// 构建单个 series（原 `set_line_type` 中 series 对象复用）。
pub fn build_line_series(name: &str, data: Vec<LineDataPoint>) -> LineSeries {
    LineSeries {
        name: name.to_string(),
        series_type: "line".to_string(),
        smooth: false,
        show_symbol: false,
        data,
    }
}

/// 计算 tooltip 宽度（原 `seriesCount < 4 ? 180 : Math.ceil(seriesCount / 4) * 180`）。
pub fn tooltip_width(series_count: usize) -> usize {
    if series_count < 4 {
        180
    } else {
        ((series_count + 3) / 4) * 180
    }
}

/// 为某个查询生成全部 series（单结果或数组结果的两种情况）。
pub fn build_series_for_query(query: &ChartQuery, index: usize, line: &Value) -> Vec<LineSeries> {
    let mut series_list = Vec::new();
    let legend_name = query
        .sqls
        .get(index)
        .and_then(|s| s.series_name.clone())
        .unwrap_or_default();
    match line {
        Value::Array(items) => {
            if items.is_empty() {
                series_list.push(build_line_series(&format!("系列{}", index + 1), Vec::new()));
            } else {
                for item in items {
                    let device = item
                        .get("metric")
                        .and_then(|m| m.get("device"))
                        .and_then(|d| d.as_str())
                        .unwrap_or("");
                    let name = localize_device_name(device);
                    let values = item
                        .get("values")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    series_list.push(build_line_series(
                        &name,
                        handle_line_data(&values, &query.target),
                    ));
                }
            }
        }
        Value::Object(_) => {
            let values = line
                .get("values")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if !values.is_empty() {
                series_list.push(build_line_series(
                    &legend_name,
                    handle_line_data(&values, &query.target),
                ));
            }
        }
        _ => {}
    }
    series_list
}
