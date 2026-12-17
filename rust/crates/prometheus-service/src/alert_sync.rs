//! 告警增量同步核心逻辑。
//!
//! 对应 `server/service/alertservice.go` 的 `processAlerts` / `getDBAlertKey` /
//! `getAlertKey` / `utcTimeToAsia`。
//!
//! 语义：
//! - 旧告警中消失的记录：更新其 `alert_end_time` 为当前时间；
//! - 新出现的告警：以 activeAt（转上海时区）作为 alert_time 写入数据库。

use std::collections::HashMap;

use prometheus_common::{now_shanghai_string, rfc3339_to_shanghai, Result};
use prometheus_dao::alert_save::{save_alert_list, update_alert};
use prometheus_model::{Alert, AlertResponse};

/// 数据库告警 key：`name--group--ip`（原 `getDBAlertKey`）。
pub fn get_db_alert_key(alert_item: &Alert) -> String {
    alert_item.db_key()
}

/// 远端告警 key：`name--group--ip`（原 `getAlertKey`）。
