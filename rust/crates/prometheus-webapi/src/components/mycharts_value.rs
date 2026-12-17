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
