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
    pub resizable: bool,
    pub responsive: bool,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            draggable: true,
            resizable: true,
            responsive: true,
        }
    }
}

/// 布局容器配置（原 `layoutConfig`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutConfig {
    /// 默认高度 330。
    pub height: i32,
    /// 是否可拖拽或改变大小。
    pub dialog_visible: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            height: 330,
            dialog_visible: false,
        }
    }
}

/// 布局高度常量（原 `layoutHeight = 130`）。
pub const LAYOUT_HEIGHT: i32 = 130;

/// 网格组件状态。
#[derive(Debug, Clone)]
pub struct GridLayout {
    pub grid: GridConfig,
    pub layout: Vec<GridItem>,
    pub layout_config: LayoutConfig,
    /// 已注册图表组件数量（对应 `chart` ref 数组）。
    pub chart_count: usize,
}

impl Default for GridLayout {
    fn default() -> Self {
        Self {
            grid: GridConfig::default(),
            layout: default_layout(),
            layout_config: LayoutConfig::default(),
            chart_count: 0,
        }
    }
}

impl GridLayout {
    /// 尺寸变化后刷新指定图表（原 `SizeAutoChange`）。
    pub fn size_auto_change(&mut self, i: usize) -> Option<usize> {
        if i < self.chart_count {
            Some(i)
        } else {
            None
        }
    }

    /// 初始化所有图表大小（原 `onMounted` 中循环 resize）。
    pub fn resize_all(&self) -> Vec<usize> {
        (0..self.chart_count).collect()
