//! 告警搜索分流（对应 `server/service/alertservice.go` 的 `SearchAlerts`）。
//!
//! 根据 `alertStatus` 取值（活跃/待处理/已处理）分派到 DAO 的不同查询函数。

use prometheus_common::{Result, COMPLETED, FIRING, WAIT_PROCESS};
use prometheus_dao::alert_filter::AlertFilter;
use prometheus_dao::alert_query::{search_alerts_completed, search_alerts_firing};
use prometheus_dao::alert_wait::search_alerts_wait_process;
use prometheus_model::{Alert, AlertTime};

/// 搜索告警并按状态分流（原 `service.SearchAlerts`）。
pub fn search_alerts(
    name_filter: &str,
    ip_filter: &str,
    level_filter: &str,
    state_filter: &str,
    alert_status: &str,
    start_range: AlertTime,
    end_range: AlertTime,
) -> Result<(Vec<Alert>, i32)> {
    let filter = AlertFilter::new(
        name_filter,
        ip_filter,
