//! 监控大屏布局 store（对应 `web/src/store/charts.ts` 的 `useLayoutStore`）。
//!
//! 原实现导出模块级 `startTime` / `endTime`（当前时间前 2 小时与当前时间），
//! state `layout_option` 为 16 个面板，actions：`initLayout`、`addLayout`。

use std::sync::{Arc, RwLock};

use prometheus_model::web_chart::ChartPanel;

use crate::store::layout_charts::dynamic_panels;
use crate::store::layout_static::static_panels;

/// 默认起始时间（秒）：当前时间 - 2 小时。
pub fn start_time() -> i64 {
    chrono::Utc::now().timestamp() - 60 * 60 * 2
}

/// 默认结束时间（秒）：当前时间。
pub fn end_time() -> i64 {
    chrono::Utc::now().timestamp()
}

/// 构造默认 layout_option（16 个面板）。
pub fn default_layout() -> Vec<ChartPanel> {
    let mut panels = static_panels();
    panels.extend(dynamic_panels());
    panels
}

/// 布局 store。
#[derive(Debug, Clone)]
pub struct LayoutStore {
    layout_option: Arc<RwLock<Vec<ChartPanel>>>,
}

impl Default for LayoutStore {
    fn default() -> Self {
        Self {
            layout_option: Arc::new(RwLock::new(default_layout())),
        }
    }
}

impl LayoutStore {
    /// 创建 store（含默认布局）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 读取全部面板。
    pub fn layout_option(&self) -> Vec<ChartPanel> {
        self.layout_option
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// action initLayout：整表替换布局。
    pub fn init_layout(&self, layout: Vec<ChartPanel>) {
        if let Ok(mut guard) = self.layout_option.write() {
            *guard = layout;
        }
    }

    /// action addLayout：追加一个面板。
    pub fn add_layout(&self, layout: ChartPanel) {
        if let Ok(mut guard) = self.layout_option.write() {
            guard.push(layout);
        }
    }

    /// 统计启用显示的面板数量。
    pub fn visible_count(&self) -> usize {
        self.layout_option()
            .iter()
            .filter(|p| p.display)
            .count()
    }

    /// 查找指定 id 的面板。
    pub fn find_panel(&self, id: &str) -> Option<ChartPanel> {
        self.layout_option()
            .into_iter()
            .find(|p| p.id == id)
    }
}

/// 全局默认 store（对应前端 Pinia 单例）。
pub fn layout_store() -> LayoutStore {
    LayoutStore::new()
}
