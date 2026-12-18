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

/// 按 uuid 删除监控目标（原 `dao.DeletePrometheusTarget`，Unscoped 物理删除）。
pub fn delete_prometheus_target(point_val: &PrometheusTarget) -> Result<()> {
    let db = store();
    let mut list = db.targets.write().unwrap();
    list.retain(|t| t.uuid != point_val.uuid);
    Ok(())
}

/// 判断 uuid 是否已存在（原 `dao.IsExistTargetUUID`）。
pub fn is_exist_target_uuid(uuid_str: &str) -> Result<bool> {
    let db = store();
    let list = db.targets.read().unwrap();
    Ok(list.iter().any(|t| t.uuid == uuid_str))
}

/// 构造查询数据库失败错误（按原函数签名语义）。
pub fn query_db_error(err: &str) -> AppError {
    AppError::biz(format!("查询数据库失败：{}", err))
}
