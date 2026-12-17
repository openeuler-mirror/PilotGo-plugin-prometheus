//! 每秒计算各进程 TCP 收发速率并打印。
//!
//! 对应 `agent/probes/network/flow/flowdata.go` 的 `TcpNetFlow`：
//! 每 1 秒遍历 `ProcTcpMetricsMap`，用当前 Tx/Rx 减去 TxLatest/RxLatest 得到流转速率，
//! 更新 latest 字段与 flow map。

use std::time::Duration;

use tokio::sync::watch;

use crate::global::meta::global_proc_tcp_manager;

/// 计算单个 pid 的速率（原 `TcpNetFlow` 中 Range 回调逻辑）。
///
/// 返回 `(tx_flow, rx_flow)`；若 pid 不存在返回 None。
pub fn compute_flow_for_pid(pid: u32) -> Option<(u64, u64)> {
    let manager = global_proc_tcp_manager();
    let mut metrics_map = manager.proc_tcp_metrics_map.write().ok()?;
    let proc_metrics = metrics_map.get_mut(&pid)?;

    let tx_flow = proc_metrics
        .tcp_metrics
        .tx
        .saturating_sub(proc_metrics.tx_latest);
    let rx_flow = proc_metrics
        .tcp_metrics
        .rx
        .saturating_sub(proc_metrics.rx_latest);

    if proc_metrics.tcp_metrics.tx < proc_metrics.tx_latest {
        tracing::debug!(
            ">>>tx: {}, txlatest: {}",
            proc_metrics.tcp_metrics.tx,
            proc_metrics.tx_latest
        );
    }

    proc_metrics.tx_latest = proc_metrics.tcp_metrics.tx;
    proc_metrics.rx_latest = proc_metrics.tcp_metrics.rx;

    let mut flow_map = manager.proc_tcp_flow_map.write().ok()?;
    if let Some(proc_flow) = flow_map.get_mut(&pid) {
