//! ECharts 主题配置（对应 `web/src/components/index.ts` 的 `bar_opt` / `line_opt` / `gauge_opt`）。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 主题色表（原 `e_colors`）。
pub const E_COLORS: [&str; 8] = [
    "#2988f1", "#f8b238", "#b477f7", "#00c69e", "#ff79c2", "#40b85b", "#e24d42", "#ba43a9",
];

/// 坐标轴配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisOption {
    #[serde(rename = "type")]
    pub axis_type: String,
    #[serde(default)]
    pub data: Vec<String>,
    #[serde(default)]
    pub min: Option<Value>,
    #[serde(rename = "boundaryGap", default)]
    pub boundary_gap: Option<Value>,
}

/// tooltip 配置。
