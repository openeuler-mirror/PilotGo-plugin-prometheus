//! 监控大屏页面逻辑（对应 `web/src/views/HomeView.vue`）。
//!
//! 行为：
//! - `getPromRules().then`：筛选 `status === 'success'` 后读取 `activeTargets` 作为 macIps，
//!   并把第一个目标的 `labels.instance` 写入 MacStore；
//! - `changeDate`：把选择的日期范围转秒写入 startTime/endTime，未选时回退默认 2 小时；
//! - `SizeAutoChange`：图表尺寸变化时触发 resize。

use serde_json::Value;

use crate::store::charts::LayoutStore;
use crate::store::mac::MacStore;

/// 大屏页面状态。
#[derive(Debug, Clone)]
pub struct HomeView {
    pub mac_ip: String,
    pub mac_ips: Vec<String>,
    pub date_range: Option<(i64, i64)>,
    pub start_time: i64,
    pub end_time: i64,
    pub time_change: f64,
    pub layout: LayoutStore,
    pub mac_store: MacStore,
}

impl Default for HomeView {
    fn default() -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            mac_ip: String::new(),
            mac_ips: Vec::new(),
            date_range: Some(((now - 7200) * 1000, now * 1000)),
            start_time: now - 60 * 60 * 2,
            end_time: now,
            time_change: 0.0,
            layout: LayoutStore::new(),
            mac_store: MacStore::new(),
        }
    }
}

impl HomeView {
    /// 处理 targets 接口响应（原 `getPromRules().then(...)`）。
    pub fn apply_prom_rules(&mut self, resp: &Value) {
        let status = resp
            .get("data")
            .and_then(|d| d.get("status"))
            .and_then(|s| s.as_str())
            .or_else(|| resp.get("status").and_then(|s| s.as_str()))
            .unwrap_or("");
        if status != "success" {
            return;
        }
        let active = resp
            .get("data")
            .and_then(|d| d.get("data"))
            .and_then(|d| d.get("activeTargets"))
            .and_then(|t| t.as_array())
            .cloned()
            .unwrap_or_default();
        self.mac_ips = active
            .iter()
            .filter_map(|t| {
                t.get("labels")
                    .and_then(|l| l.get("instance"))
                    .and_then(|i| i.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        if let Some(first) = self.mac_ips.first() {
            self.mac_ip = first.clone();
            self.mac_store.set_mac_ip(first);
        }
    }

    /// IP 选择变化（原 `handleChangeIp`）。
    pub fn handle_change_ip(&mut self, ip: &str) {
        if !ip.is_empty() {
            self.mac_ip = ip.to_string();
            self.mac_store.set_mac_ip(ip);
        }
    }

    /// 时间范围变化（原 `changeDate`）。
    pub fn change_date(&mut self, value: Option<(i64, i64)>) {
        self.time_change = 500.0;
        match value {
            Some((start_ms, end_ms)) => {
                self.start_time = start_ms / 1000;
                self.end_time = end_ms / 1000;
            }
            None => {
                let now = chrono::Utc::now().timestamp();
                self.start_time = now - 3600 * 2;
                self.end_time = now;
            }
        }
    }

    /// 图表尺寸自动调整（原 `SizeAutoChange`）。
    pub fn size_auto_change(&self, index: usize, is_chart: bool) -> Option<usize> {
        if is_chart {
            Some(index)
        } else {
            None
        }
    }

    /// 当前图表面板数量。
    pub fn chart_count(&self) -> usize {
        self.layout.layout_option().len()
    }
}
