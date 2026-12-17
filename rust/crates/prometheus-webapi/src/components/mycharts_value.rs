//! MyEcharts 数值/仪表盘/表格处理（对应 `web/src/components/MyEcharts.vue` 的
//! `set_value_type`、`set_gauge_type`、`set_table_type`、`getValueFromPath`）。

use serde_json::Value;

use crate::utils::chart_data::{handle_byte, nested_array};

/// 提取 Prometheus 瞬时值 `[ts, "x"]` 的第二个元素文本。
pub fn extract_value(result: &Value) -> String {
    result
        .get("value")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.get(1))
        .map(|v| match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_else(|| "0.00".to_string())
}

/// 设置数值类型数据（原 `set_value_type`）返回展示值文本。
pub fn set_value_type(target: &str, float: i32, result: &Value) -> String {
    let raw = extract_value(result);
    let parsed = raw.trim().parse::<f64>().unwrap_or(0.0);
    match target {
        "value_series" => format!("{:.*}", float.max(0) as usize, parsed),
        "byte2GB_series" => handle_byte(&raw, float.max(0) as usize, "GB"),
        "byte2KB_series" => handle_byte(&raw, float.max(0) as usize, "KB"),
        "num_series" => {
            let num = parsed / 1000.0;
            if num <= 1.0 {
                format!("{}", num * 1000.0)
            } else {
                format!("{:.*}", float.max(0) as usize, num)
            }
        }
        _ => String::new(),
    }
}

/// 设置仪表盘数据（原 `set_gauge_type`），返回仪表盘值与 formatter 后缀。
pub fn set_gauge_type(target: &str, float: i32, unit: &str, result: &Value) -> (String, String) {
    let raw = extract_value(result);
    let parsed = raw.trim().parse::<f64>().unwrap_or(0.0);
    let mut formatter = format!("{{value}}{}", unit);
    let value = match target {
        "percent_series" => format!("{:.*}", float.max(0) as usize, parsed),
        "num_series" => {
            let num = parsed / 1000.0;
            if num <= 1.0 {
                format!("{}", num * 1000.0)
            } else {
                formatter = "{value}K".to_string();
                format!("{:.*}", float.max(0) as usize, num)
            }
        }
        _ => format!("{:.*}", float.max(0) as usize, parsed),
    };
    (value, formatter)
}

/// 读取对象路径（原 `getValueFromPath`）。
pub fn get_value_from_path(obj: &Value, path: &str) -> Value {
    let mut cur = obj;
    for part in path.split('.') {
        match cur.get(part) {
            Some(next) => cur = next,
            None => return Value::Null,
        }
    }
    cur.clone()
}

/// 表格单元格值转换（原 `set_table_type` 中 switch）。
pub fn convert_table_cell(item: &Value, value_expr: &str, value_type: &str) -> Value {
    let raw = item
        .get("value")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.get(1))
        .cloned()
        .unwrap_or(Value::Null);
    match value_type {
        "byte" => {
            let text = match &raw {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            Value::String(handle_byte(&text, 2, "GB"))
        }
        "percent" => {
            let n = raw.as_f64().unwrap_or_else(|| raw.as_str().and_then(|s| s.parse().ok()).unwrap_or(0.0));
            Value::String(format!("{:.2}%", n * 100.0))
        }
        "float" => {
            let n = raw.as_f64().unwrap_or_else(|| raw.as_str().and_then(|s| s.parse().ok()).unwrap_or(0.0));
            Value::String(format!("{:.2}", n))
        }
        _ => get_value_from_path(&serde_json::json!({"item": item}), value_expr),
    }
}

/// 表格数据整理（原 `set_table_type` 中 `nestedArray` + rowData 合并）。
///
/// 返回按行索引合并后的表格行列表。
pub fn build_table_rows(result: &[Value]) -> Vec<Value> {
    let nested = nested_array(result);
    let row_count = nested.first().map(|v| v.len()).unwrap_or(0);
    let mut rows = Vec::new();
    for index in 0..row_count {
        let mut row = serde_json::Map::new();
        for col in nested.iter() {
            if let Some(Value::Object(map)) = col.get(index) {
                for (k, v) in map {
                    row.insert(k.clone(), v.clone());
                }
            }
        }
        rows.push(Value::Object(row));
    }
    rows
}
