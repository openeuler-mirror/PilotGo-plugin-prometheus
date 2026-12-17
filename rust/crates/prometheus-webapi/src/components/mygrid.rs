//! 网格布局组件逻辑（对应 `web/src/components/MyGrid.vue`）。
//!
//! 保存 grid 配置、布局项与 `layoutHeight` / `layoutConfig`，并提供尺寸变化后的 resize 回调集合。

/// 网格项（原模板里的 `item`，`isChart` 为额外字段）。
#[derive(Debug, Clone, PartialEq)]
pub struct GridItem {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub i: String,
    pub static_item: bool,
    pub display: bool,
    pub title: Option<String>,
    pub is_chart: bool,
    pub value: Option<String>,
}

/// 网格配置（原 `grid` reactive）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridConfig {
    pub draggable: bool,
