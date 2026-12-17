//! 告警写入与更新（对应 `server/dao/alert.go` 前半部分）。

use prometheus_common::Result;
use prometheus_db::store;
use prometheus_model::Alert;

/// 保存一条告警（原 `dao.SaveAlertList`）。
pub fn save_alert_list(item: &Alert) -> Result<()> {
    let db = store();
    let mut list = db.alerts.write().unwrap();
    let mut new_item = item.clone();
    new_item.id = db.next_alert_id();
    list.push(new_item);
    Ok(())
}

/// 查询所有未结束（`alert_end_time = ''`）的告警（原 `dao.QueryCompleteAlerts`）。
pub fn query_complete_alerts() -> Result<Vec<Alert>> {
    let db = store();
    let list = db.alerts.read().unwrap();
    Ok(list.iter().filter(|a| a.alert_end_time.is_empty()).cloned().collect())
