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
