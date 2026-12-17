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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipOption {
    pub show: bool,
    pub trigger: String,
    pub confine: bool,
    #[serde(rename = "backgroundColor")]
    pub background_color: String,
    #[serde(rename = "extraCssText")]
    pub extra_css_text: String,
    #[serde(rename = "transitionDuration")]
    pub transition_duration: f64,
}

/// 折线图 series 项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineSeriesOption {
    pub name: String,
    #[serde(rename = "type")]
    pub series_type: String,
    pub smooth: bool,
    #[serde(rename = "showSymbol")]
    pub show_symbol: bool,
    pub z: i32,
    pub zlevel: i32,
    #[serde(rename = "lineStyle")]
    pub line_style: WidthStyle,
    #[serde(rename = "areaStyle")]
    pub area_style: OpacityStyle,
    pub data: Vec<Value>,
}

/// 线宽样式。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidthStyle {
    pub width: i32,
}

/// 透明度样式。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpacityStyle {
    pub opacity: f64,
}

/// 折线图配置（原 `line_opt`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineOpt {
    pub color: Vec<String>,
    pub tooltip: TooltipOption,
    pub legend: Value,
    #[serde(rename = "dataZoom")]
    pub data_zoom: Vec<Value>,
    pub grid: Value,
    #[serde(rename = "xAxis")]
    pub x_axis: AxisOption,
    #[serde(rename = "yAxis")]
    pub y_axis: AxisOption,
    pub series: Vec<LineSeriesOption>,
}

/// 构造默认折线图配置（原 `line_opt` 常量）。
pub fn line_opt() -> LineOpt {
    LineOpt {
        color: E_COLORS.iter().map(|s| s.to_string()).collect(),
        tooltip: TooltipOption {
            show: true,
            trigger: "axis".to_string(),
            confine: true,
            background_color: "rgba(255,255,255,1)".to_string(),
            extra_css_text: "min-height:130px;".to_string(),
            transition_duration: 0.4,
        },
        legend: serde_json::json!({
            "show": true,
            "orient": "horizontal",
            "right": 10,
            "top": 0,
            "textStyle": {"color": "#888"},
            "icon": "circle"
        }),
        data_zoom: vec![serde_json::json!({
            "show": true,
            "type": "slider",
            "realtime": true,
            "start": 65,
            "end": 100,
            "height": 18,
            "showDetail": false,
            "backgroundColor": "#fff",
            "borderColor": "#DDE0E7",
            "brushSelect": false,
            "handleSize": "90%",
            "handleIcon": "path://M306.1,413c0,2.2-1.8,4-4,4h-59.8c-2.2,0-4-1.8-4-4V200.8c0-2.2,1.8-4,4-4h59.8c2.2,0,4,1.8,4,4V413z"
        })],
        grid: serde_json::json!({
            "top": "12%",
            "left": "2%",
            "right": "2%",
            "bottom": "18%",
            "containLabel": true
        }),
        x_axis: AxisOption {
            axis_type: "time".to_string(),
            data: Vec::new(),
            min: None,
            boundary_gap: None,
        },
        y_axis: AxisOption {
            axis_type: "value".to_string(),
            data: Vec::new(),
            min: Some(serde_json::json!(0)),
            boundary_gap: Some(serde_json::json!([0, "100%"])),
        },
        series: vec![LineSeriesOption {
            name: String::new(),
            series_type: "line".to_string(),
            smooth: false,
            show_symbol: false,
            z: 1,
            zlevel: 1,
            line_style: WidthStyle { width: 2 },
            area_style: OpacityStyle { opacity: 0.1 },
            data: Vec::new(),
        }],
    }
}

/// 柱状图配置（原 `bar_opt`）。
pub fn bar_opt() -> Value {
    serde_json::json!({
        "color": E_COLORS,
        "xAxis": {
            "type": "category",
            "data": ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        },
        "yAxis": {"type": "value"},
        "series": [{
            "data": [120, 200, 150, 80, 70, 110, 130],
            "type": "bar",
            "showBackground": true,
            "backgroundStyle": {"color": "rgba(180, 180, 180, 0.2)"}
        }]
    })
}

/// 仪表盘配置（原 `gauge_opt`）。
pub fn gauge_opt() -> Value {
    serde_json::json!({
        "series": [{
            "type": "gauge",
            "center": ["50%", "70%"],
            "radius": "110%",
            "startAngle": 180,
            "endAngle": 0,
            "min": 0,
            "max": 100,
            "progress": {
                "show": true,
                "roundCap": true,
                "width": 10,
                "itemStyle": {
                    "color": {
                        "type": "linear",
                        "x": 0, "y": 0, "x2": 0, "y2": 1,
                        "colorStops": [
                            {"offset": 0, "color": "#2988f1"},
                            {"offset": 1, "color": "#6bccff"}
                        ],
                        "global": false
                    }
                }
            },
            "pointer": {"show": false, "itemStyle": {"color": "inherit"}},
            "axisLine": {"show": true, "roundCap": true, "lineStyle": {"width": 10}},
            "axisTick": {"show": false},
            "splitLine": {"show": false},
            "axisLabel": {"show": false},
            "anchor": {"show": false},
            "title": {"show": false},
            "detail": {
                "valueAnimation": true,
                "offsetCenter": [0, 0],
                "fontSize": 20,
                "fontWeight": "bolder",
                "formatter": "{value}",
                "color": "#222"
            },
            "data": [{"value": 64.40}]
        }]
    })
}
