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
        level_filter,
        state_filter,
        start_range,
        end_range,
    );
    let (list, total) = match alert_status {
        FIRING => search_alerts_firing(&filter)?,
        WAIT_PROCESS => search_alerts_wait_process(&filter)?,
        COMPLETED => search_alerts_completed(&filter)?,
        _ => prometheus_dao::alert_query::search_alerts(&filter)?,
    };
    Ok((list, total as i32))
}

/// 告警状态对应的查询说明。
pub fn describe_alert_status(status: &str) -> &'static str {
    match status {
        FIRING => "alert_end_time = ''",
        WAIT_PROCESS => "alert_end_time != '' AND (handle_state = '已确认' OR handle_state = '待确认')",
        COMPLETED => "handle_state = '已完成'",
        _ => "all alerts",
    }
}
