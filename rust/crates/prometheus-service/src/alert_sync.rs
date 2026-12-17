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
pub fn get_alert_key(alert_item: &AlertResponse) -> String {
    alert_item.alert_key()
}

/// UTC RFC3339 时间转上海时间字符串（原 `utcTimeToAsia`）。
pub fn utc_time_to_asia(utc_time_text: &str) -> Result<String> {
    rfc3339_to_shanghai(utc_time_text)
}

/// 以数据库旧告警为基准同步（启动阶段，原 `processAlerts(alertDao, prevAlerts)`）。
pub fn process_alerts_db(old: Vec<Alert>, new: &[AlertResponse]) -> Result<()> {
    let mut old_map: HashMap<String, Alert> = HashMap::new();
    for item in old {
        old_map.insert(get_db_alert_key(&item), item);
    }
    sync_alerts(old_map, new)
}

/// 以上一次远端告警为基准同步（轮询阶段，原 `processAlerts(prevAlerts, alertList)`）。
pub fn process_alerts_remote(old: &[AlertResponse], new: &[AlertResponse]) -> Result<()> {
    let mut old_map: HashMap<String, Alert> = HashMap::new();
    for item in old {
        let pseudo = Alert {
            alert_name: item.labels.alert_name.clone(),
            group_id: item.labels.group.clone(),
            ip: item.instance_ip(),
            ..Default::default()
        };
        old_map.insert(get_alert_key(item), pseudo);
    }
    sync_alerts(old_map, new)
}

/// 通用增量同步。
pub fn sync_alerts(old_map: HashMap<String, Alert>, new: &[AlertResponse]) -> Result<()> {
    let mut new_map: HashMap<String, AlertResponse> = HashMap::new();
    for item in new {
        new_map.insert(get_alert_key(item), item.clone());
    }

    for (item_key, prev_alert) in old_map.iter() {
        if new_map.contains_key(item_key) {
            new_map.remove(item_key);
            continue;
        }
        let end_time = now_shanghai_string();
        if let Err(e) = update_alert(
            &prev_alert.alert_name,
            &prev_alert.group_id,
            &prev_alert.ip,
            &Alert {
                alert_end_time: end_time,
                ..Default::default()
            },
        ) {
            tracing::error!(
                "Error update alert end time for alertname={},group={},ip={} :{}",
                prev_alert.alert_name,
                prev_alert.group_id,
                prev_alert.ip,
                e
            );
        }
    }

    for num in new_map.values() {
        let alert_time = utc_time_to_asia(&num.active_at)?;
        let alert = Alert {
            alert_name: num.labels.alert_name.clone(),
            group_id: num.labels.group.clone(),
            ip: num.instance_ip(),
            alert_level: num.labels.severity.clone(),
            summary: num.annotations.summary.clone(),
            metric: num.labels.metric.clone(),
            description: num.annotations.description.clone(),
            alert_time,
            ..Default::default()
        };
        if let Err(e) = save_alert_list(&alert) {
            tracing::error!("保存失败：{}", e);
        }
    }
    Ok(())
}
