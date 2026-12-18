//! 批量命令参数与结果。
//!
//! 对应 SDK `common.Batch` / `common.CmdResult` 以及 `RunCommandAsync` 的回调签名。

use prometheus_common::{Batch, CmdResult};

/// 构造批量执行参数。
pub fn build_batch(machine_uuids: Vec<String>) -> Batch {
    Batch { machine_uuids }
}

/// 命令回调结果集合（对应 Go `func(result []*common.CmdResult)`）。
pub type BatchCommandResult = Vec<CmdResult>;

/// 判断批量参数是否合法（uuid 列表非空）。
pub fn validate_batch(batch: &Batch) -> std::result::Result<(), String> {
    if batch.machine_uuids.is_empty() {
        return Err("machine uuids is empty".to_string());
    }
    if batch.machine_uuids.iter().any(|u| u.trim().is_empty()) {
        return Err("machine uuid contains empty value".to_string());
    }
    Ok(())
