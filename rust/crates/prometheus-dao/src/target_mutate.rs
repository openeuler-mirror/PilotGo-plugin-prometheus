//! 监控目标增删与存在性判断（对应 `server/dao/target.go`）。

use prometheus_common::{AppError, Result};
use prometheus_db::store;
use prometheus_model::PrometheusTarget;

/// 新增监控目标（原 `dao.AddPrometheusTarget`）。
///
/// 原实现只拷贝 UUID / TargetIP / Port 三个字段后 `Save`。
pub fn add_prometheus_target(point_val: &PrometheusTarget) -> Result<()> {
    let db = store();
    let mut list = db.targets.write().unwrap();
    list.push(PrometheusTarget {
        id: db.next_target_id(),
        uuid: point_val.uuid.clone(),
        target_ip: point_val.target_ip.clone(),
        port: point_val.port.clone(),
    });
    Ok(())
}
