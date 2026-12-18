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
    pub command_kind: String,
}

impl ProcessResultContext {
    /// 构造上下文。
    pub fn new(command_kind: &str) -> Self {
        Self {
            command_kind: command_kind.to_string(),
        }
    }
}

/// 判断命令输出是否包含成功关键字（原 `ResultOptStdout`）。
pub fn result_opt_stdout(result: &CmdResult) -> bool {
    RESULT_OK_MSG
        .iter()
        .any(|message| result.stdout.contains(message))
}

/// 处理单台机器的命令结果（原 `service.ProcessResult`）。
pub fn process_result(res: &CmdResult, command_kind: &str) -> Result<()> {
    let ctx = ProcessResultContext::new(command_kind);
    process_result_with_context(res, &ctx)
}

/// 带上下文处理命令结果。
pub fn process_result_with_context(res: &CmdResult, ctx: &ProcessResultContext) -> Result<()> {
    let query_result = PrometheusTarget {
        uuid: res.machine_uuid.clone(),
        target_ip: res.machine_ip.clone(),
        port: NODE_EXPORTER_PORT.to_string(),
        ..Default::default()
    };
    tracing::info!("node-exporter安装状态:\n{:?}", res);
    let ok = is_exist_target_uuid(&res.machine_uuid)?;

    if !ok && ctx.command_kind == COMMAND_INSTALL_TYPE && result_opt_stdout(res) {
        if let Err(e) = add_prometheus_target(&query_result) {
            return Err(AppError::biz(format!("保存结果失败：{}", e)));
        }
    }
    if ok && ctx.command_kind == COMMAND_REMOVE_TYPE && result_opt_stdout(res) {
        if let Err(e) = delete_prometheus_target(&query_result) {
            return Err(AppError::biz(format!("删除prometheus target失败: {}", e)));
        }
    }
    Ok(())
}
