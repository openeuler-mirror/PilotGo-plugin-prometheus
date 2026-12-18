//! 远程命令执行结果处理（对应 `server/service/runresult.go`）。
//!
//! 安装 node_exporter 成功且目标不存在 → 写入 prometheus_target；
//! 卸载成功且目标存在 → 删除 prometheus_target。

use prometheus_common::{
    CmdResult, AppError, Result, COMMAND_INSTALL_TYPE, COMMAND_REMOVE_TYPE, NODE_EXPORTER_PORT,
    RESULT_OK_MSG,
};
use prometheus_dao::target_mutate::{
    add_prometheus_target, delete_prometheus_target, is_exist_target_uuid,
};
use prometheus_model::PrometheusTarget;

/// 命令处理上下文（便于测试注入）。
#[derive(Debug, Clone)]
pub struct ProcessResultContext {
