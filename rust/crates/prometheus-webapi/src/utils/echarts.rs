//! ECharts 按需引入配置（对应 `web/src/utils/echarts.ts`）。
//!
//! 原文件从 `echarts/core`、`echarts/charts`、`echarts/components`、
//! `echarts/features`、`echarts/renderers` 引入并 `echarts.use([...])`；
//! Rust 侧以组件注册清单表达同等信息。

/// ECharts 模块类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EChartsModuleKind {
    Chart,
    Component,
    Feature,
    Renderer,
}

/// 注册项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EChartsModule {
    pub name: &'static str,
    pub kind: EChartsModuleKind,
}

/// 已注册模块清单（原 `echarts.use([...])`）。
pub const REGISTERED_MODULES: [EChartsModule; 10] = [
    EChartsModule { name: "TitleComponent", kind: EChartsModuleKind::Component },
    EChartsModule { name: "TooltipComponent", kind: EChartsModuleKind::Component },
    EChartsModule { name: "GridComponent", kind: EChartsModuleKind::Component },
    EChartsModule { name: "DatasetComponent", kind: EChartsModuleKind::Component },
    EChartsModule { name: "TransformComponent", kind: EChartsModuleKind::Component },
    EChartsModule { name: "BarChart", kind: EChartsModuleKind::Chart },
    EChartsModule { name: "LineChart", kind: EChartsModuleKind::Chart },
    EChartsModule { name: "LabelLayout", kind: EChartsModuleKind::Feature },
    EChartsModule { name: "UniversalTransition", kind: EChartsModuleKind::Feature },
    EChartsModule { name: "CanvasRenderer", kind: EChartsModuleKind::Renderer },
];

/// 返回已注册组件名列表。
pub fn ec_option_components() -> Vec<&'static str> {
    REGISTERED_MODULES.iter().map(|m| m.name).collect()
}

/// 判断某模块是否已注册。
pub fn is_module_registered(name: &str) -> bool {
    REGISTERED_MODULES.iter().any(|m| m.name == name)
}

/// 返回指定类别的模块。
pub fn modules_by_kind(kind: EChartsModuleKind) -> Vec<&'static str> {
    REGISTERED_MODULES
        .iter()
        .filter(|m| m.kind == kind)
        .map(|m| m.name)
        .collect()
}
