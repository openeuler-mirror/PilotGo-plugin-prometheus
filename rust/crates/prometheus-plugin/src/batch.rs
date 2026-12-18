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
}

/// 生成模拟执行结果（无真实 Agent 时的桩实现）。
pub fn stub_results(batch: &Batch, command: &str) -> BatchCommandResult {
    let stdout = if command.contains("install") {
        "安装成功"
    } else {
        "卸载成功"
    };
    batch
        .machine_uuids
        .iter()
        .enumerate()
        .map(|(idx, uuid)| CmdResult {
            machine_uuid: uuid.clone(),
            machine_ip: format!("10.0.0.{}", idx + 1),
            stdout: stdout.to_string(),
            stderr: String::new(),
            exit_code: 0,
        })
        .collect()
}
