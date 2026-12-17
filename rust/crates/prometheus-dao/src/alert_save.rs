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
}

/// 将补丁字段合并进目标告警（模拟 gorm `Updates` 只更新非零值）。
pub fn merge_nonzero(dst: &mut Alert, patch: &Alert) {
    if !patch.alert_name.is_empty() {
        dst.alert_name = patch.alert_name.clone();
    }
    if !patch.group_id.is_empty() {
        dst.group_id = patch.group_id.clone();
    }
    if !patch.ip.is_empty() {
        dst.ip = patch.ip.clone();
    }
    if !patch.alert_level.is_empty() {
        dst.alert_level = patch.alert_level.clone();
    }
    if !patch.summary.is_empty() {
        dst.summary = patch.summary.clone();
    }
    if !patch.metric.is_empty() {
        dst.metric = patch.metric.clone();
    }
    if !patch.description.is_empty() {
        dst.description = patch.description.clone();
    }
    if !patch.alert_time.is_empty() {
        dst.alert_time = patch.alert_time.clone();
    }
    if !patch.alert_end_time.is_empty() {
        dst.alert_end_time = patch.alert_end_time.clone();
    }
    if !patch.confirm_time.is_empty() {
        dst.confirm_time = patch.confirm_time.clone();
    }
    if !patch.complete_time.is_empty() {
        dst.complete_time = patch.complete_time.clone();
    }
    if !patch.handle_state.is_empty() {
        dst.handle_state = patch.handle_state.clone();
    }
}

/// 更新指定 (name, group, ip) 最新一条告警（原 `dao.UpdateAlert`）。
///
/// 原实现：`Order("id desc").Limit(1).Pluck("id")` 找到最新 id，
/// 再以 `id = ? AND alert_name = ? AND group_id = ? AND ip = ?` 更新。
pub fn update_alert(name_filter: &str, group_id: &str, ip_filter: &str, patch: &Alert) -> Result<()> {
    let db = store();
    let mut list = db.alerts.write().unwrap();
    let latest_id = list
        .iter()
        .filter(|a| a.alert_name == name_filter && a.group_id == group_id && a.ip == ip_filter)
        .map(|a| a.id)
        .max();
    if let Some(id) = latest_id {
        if let Some(dst) = list.iter_mut().find(|a| a.id == id) {
            merge_nonzero(dst, patch);
        }
    }
    Ok(())
}
