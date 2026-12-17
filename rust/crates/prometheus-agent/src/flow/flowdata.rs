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
        proc_flow.tx_flow = tx_flow;
        proc_flow.rx_flow = rx_flow;
    }
    Some((tx_flow, rx_flow))
}

/// 轮询主循环（原 `flow.TcpNetFlow`）。
pub async fn tcp_net_flow(mut stop_ch: watch::Receiver<bool>) {
    let mut ticker = tokio::time::interval(Duration::from_secs(1));
    loop {
        if *stop_ch.borrow() {
            return;
        }
        tokio::select! {
            changed = stop_ch.changed() => {
                if changed.is_err() || *stop_ch.borrow() {
                    return;
                }
            }
            _ = ticker.tick() => {
                let pids: Vec<u32> = match global_proc_tcp_manager().proc_tcp_metrics_map.read() {
                    Ok(m) => m.keys().copied().collect(),
                    Err(_) => Vec::new(),
                };
                for pid in pids {
                    if let Some((tx, rx)) = compute_flow_for_pid(pid) {
                        log_flow_line(pid, tx, rx);
                    }
                }
            }
        }
    }
}

/// 打印一行流量日志（对应 Go 中的 `fmt.Printf` 彩色输出）。
fn log_flow_line(pid: u32, tx_flow: u64, rx_flow: u64) {
    let manager = global_proc_tcp_manager();
    let (comm, role, clients, s_ip, s_port) = match manager.proc_tcp_metrics_map.read() {
        Ok(m) => match m.get(&pid) {
            Some(pm) => (
                pm.tcp_metrics.comm.clone(),
                pm.tcp_metrics.role.clone(),
                pm.tcp_metrics.clients_addr_map.len(),
                pm.tcp_metrics.s_ip.clone(),
                pm.tcp_metrics.s_port,
            ),
            None => (String::new(), String::new(), 0, String::new(), 0),
        },
        Err(_) => (String::new(), String::new(), 0, String::new(), 0),
    };
    tracing::info!(
        "comm: {} pid: {} role: {} clients({})->server({}:{}) tx: {} Byte/s rx: {} Byte/s",
        comm,
        pid,
        role,
        clients,
        s_ip,
        s_port,
        tx_flow,
        rx_flow
    );
}
