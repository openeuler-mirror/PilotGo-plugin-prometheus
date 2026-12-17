//! 图表数据工具（对应 `web/src/components/index.ts` 的数据处理函数部分）。
//!
//! - `startTime` / `endTime`
//! - `filterProm`：过滤 Prometheus 查询结果
//! - `deepClone`：深拷贝
//! - `filterNonEmptyObjects` / `nestedArray`
//! - `handle_byte`：字节单位换算

use serde_json::Value;

/// 默认起始时间（秒）：当前 - 2 小时。
pub fn start_time() -> i64 {
    chrono::Utc::now().timestamp() - 60 * 60 * 2
}

/// 默认结束时间（秒）：当前时间。
pub fn end_time() -> i64 {
    chrono::Utc::now().timestamp()
}

/// 过滤 Prometheus 接口返回的数据（原 `filterProm`）。
///
/// 若 `status == success` 且 `result` 非空：
/// - result 长度为 1 时返回单个对象；
/// - 否则返回数组；
/// - 否则返回空数组。
pub fn filter_prom(res: &Value) -> Value {
    let status_ok = res
        .get("data")
        .and_then(|d| d.get("status"))
        .and_then(|s| s.as_str())
        .map(|s| s == "success")
        .unwrap_or(false);
    if !status_ok {
        return Value::Array(Vec::new());
    }
    let result = res
        .get("data")
        .and_then(|d| d.get("data"))
        .and_then(|d| d.get("result"));
    match result {
        Some(Value::Array(items)) if items.len() == 1 => items[0].clone(),
        Some(Value::Array(items)) if !items.is_empty() => Value::Array(items.clone()),
        _ => Value::Array(Vec::new()),
    }
}

/// 深拷贝 JSON 值（原 `deepClone` 通过 JSON 序列化实现）。
pub fn deep_clone<T: serde::Serialize + serde::de::DeserializeOwned>(value: &T) -> T {
    let text = serde_json::to_string(value).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_else(|_| serde_json::from_str("null").unwrap())
}

/// 过滤嵌套数组中的非空对象（原 `filterNonEmptyObjects`）。
pub fn filter_non_empty_objects(arr: &[Value]) -> Vec<Value> {
    let mut acc: Vec<Value> = Vec::new();
    for inner in arr {
        match inner {
            Value::Array(items) => {
                for item in items {
                    if let Value::Object(map) = item {
                        if !map.is_empty() {
                            acc.push(item.clone());
                        }
                    }
                }
            }
            other => acc.push(other.clone()),
        }
    }
    acc
}

/// 给对象数组的每个元素嵌套数组（原 `nestedArray`）。
pub fn nested_array(arr: &[Value]) -> Vec<Vec<Value>> {
    arr.iter()
        .map(|item| match item {
            Value::Array(items) => items.clone(),
            other => vec![other.clone()],
        })
        .collect()
}

/// 处理字节类型数据（原 `handle_byte`）。
pub fn handle_byte(value: &str, float: usize, unit: &str) -> String {
    let parsed: f64 = value.trim().parse().unwrap_or(0.0);
    let converted = match unit {
        "GB" => parsed / 1024.0 / 1024.0 / 1024.0,
        "KB" => parsed / 1024.0,
        _ => parsed / 1024.0 / 1024.0,
    };
    format!("{:.*}", float, converted)
}
