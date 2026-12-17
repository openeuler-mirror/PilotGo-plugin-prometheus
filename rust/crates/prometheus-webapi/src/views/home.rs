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
