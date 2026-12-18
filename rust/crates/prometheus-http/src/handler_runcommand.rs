//! 远程安装/卸载 exporter handler（对应 `server/httphandler/runresult.go` 的 `RunCommand`）。

use axum::extract::Query;
use axum::Json;
use prometheus_common::{
    ApiResponse, Batch, CmdResult, COMMAND_INSTALL_CMD, COMMAND_INSTALL_TYPE, COMMAND_REMOVE_CMD,
    COMMAND_REMOVE_TYPE,
};
use prometheus_model::RunCommandBody;
use prometheus_plugin::{build_batch, run_command_async};
use prometheus_service::runresult::process_result;

use crate::params::RunCommandQuery;

/// 选择命令文本（原 `commandKind` 判断）。
pub fn resolve_command(command_kind: &str) -> Result<&'static str, String> {
    if command_kind == COMMAND_INSTALL_TYPE {
        Ok(COMMAND_INSTALL_CMD)
    } else if command_kind == COMMAND_REMOVE_TYPE {
        Ok(COMMAND_REMOVE_CMD)
    } else {
        Err("请重新检查命令参数type".to_string())
    }
}

/// 处理命令回传结果（原 `run_result` 闭包）。
pub fn handle_command_results(results: Vec<CmdResult>, command_kind: &str) {
    for res in results.iter() {
        if let Err(e) = process_result(res, command_kind) {
            tracing::error!("处理结果失败：{}", e);
        }
    }
}

