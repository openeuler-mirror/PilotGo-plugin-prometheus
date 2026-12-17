//! TCP 网络流量事件处理与主循环。
//!
//! 对应 `agent/probes/network/src/tcp_netflow.go` 的 `AddProcTcp` 与 `Netflow`。

use std::time::Duration;

use prometheus_common::Result;
use tokio::sync::watch;

use crate::ebpf::bpf_load::{EbpfLoader, StubEbpfLoader};
use crate::ebpf::bpf_objects::BpfTcpMetrics;
use crate::global::meta::{global_proc_tcp_manager, ProcTcpFlow, ProcTcpMetrics, TcpMetrics};
use crate::global::tools::{int_to_ip, is_addr_valid};

/// role 数值转角色名（原 `AddProcTcp` 中 switch）。
pub fn role_name(role: u16) -> &'static str {
    match role {
        1 => "client",
        0 => "server",
        _ => "",
    }
}

/// comm 字节数组转字符串（截断到 NUL）。
pub fn comm_to_string(comm: &[u8; 16]) -> String {
    let end = comm.iter().position(|b| *b == 0).unwrap_or(comm.len());
    String::from_utf8_lossy(&comm[..end]).into_owned()
}

/// 清理不可达客户端地址并插入新地址（对应 `Clients_addr_map.Range/Delete/Store`）。
pub fn refresh_client_addrs(tcp_metrics: &mut TcpMetrics, client_addr: &str) {
    if tcp_metrics.clients_addr_map.contains(client_addr) {
        return;
    }
    // TODO: client port 可能被其他进程占用。
    let stale: Vec<String> = tcp_metrics
        .clients_addr_map
        .iter()
        .filter(|addr| !is_addr_valid(addr))
        .cloned()
        .collect();
    for addr in stale {
        tcp_metrics.clients_addr_map.remove(&addr);
    }
    tcp_metrics.clients_addr_map.insert(client_addr.to_string());
}

/// 聚合一条 BPF 事件到全局管理器（原 `AddProcTcp`）。
pub fn add_proc_tcp(bpf: &BpfTcpMetrics) -> TcpMetrics {
    let manager = global_proc_tcp_manager();
    let client_addr = format!("{}:{}", int_to_ip(bpf.c_ip), bpf.c_port);

    let mut base = TcpMetrics {
        pid: bpf.pid,
        s_ip: int_to_ip(bpf.s_ip),
        s_port: bpf.s_port,
        family: bpf.family,
        role: role_name(bpf.role).to_string(),
        comm: comm_to_string(&bpf.comm),
        opt_family: bpf.opt_family,
        opt_c_ip: bpf.opt_c_ip,
        rx: bpf.rx,
        tx: bpf.tx,
        ..Default::default()
    };
    base.clients_addr_map.insert(client_addr.clone());

    // 已存在该 pid：累加流量、更新地址并返回最新指标。
    let existing = {
        let mut metrics_map = manager.proc_tcp_metrics_map.write().unwrap();
        metrics_map.get_mut(&bpf.pid).map(|proc_metrics| {
            proc_metrics.tcp_metrics.rx += bpf.rx;
            proc_metrics.tcp_metrics.tx += bpf.tx;
            proc_metrics.tcp_metrics.role = base.role.clone();
            proc_metrics.tcp_metrics.s_ip = base.s_ip.clone();
            proc_metrics.tcp_metrics.s_port = base.s_port;
            refresh_client_addrs(&mut proc_metrics.tcp_metrics, &client_addr);
            proc_metrics.tcp_metrics.clone()
        })
    };

    if let Some(result) = existing {
        let mut flow_map = manager.proc_tcp_flow_map.write().unwrap();
        if let Some(proc_flow) = flow_map.get_mut(&bpf.pid) {
            proc_flow.tcp_metrics.role = base.role.clone();
            proc_flow.tcp_metrics.s_ip = base.s_ip.clone();
            proc_flow.tcp_metrics.s_port = base.s_port;
            refresh_client_addrs(&mut proc_flow.tcp_metrics, &client_addr);
        }
        return result;
    }

    // 首次见到该 pid：同时初始化 metrics 与 flow。
    {
        let mut metrics_map = manager.proc_tcp_metrics_map.write().unwrap();
        metrics_map.insert(
            bpf.pid,
            ProcTcpMetrics {
                tcp_metrics: base.clone(),
                rx_latest: 0,
                tx_latest: 0,
            },
        );
    }
    {
        let mut flow_map = manager.proc_tcp_flow_map.write().unwrap();
        flow_map.insert(
            bpf.pid,
            ProcTcpFlow {
                tcp_metrics: base.clone(),
                rx_flow: 0,
                tx_flow: 0,
            },
        );
    }
    base
}

/// 事件循环（原 `src.Netflow`，桩实现使用 StubEbpfLoader）。
pub async fn netflow(mut stop: watch::Receiver<bool>, mut loader: Box<dyn EbpfLoader>) {
    if let Err(e) = loader.remove_memlock() {
        tracing::error!("remove memlock failed: {}", e);
        return;
    }
    loop {
        if *stop.borrow() {
            tracing::info!("Received signal, exiting..");
            break;
        }
        match loader.poll_event() {
            Ok(Some(metrics)) => {
                add_proc_tcp(&metrics);
            }
            Ok(None) => {
                tokio::select! {
                    changed = stop.changed() => {
                        if changed.is_err() || *stop.borrow() {
                            tracing::info!("Received signal, exiting..");
                            break;
                        }
                    }
                    _ = tokio::time::sleep(Duration::from_millis(10)) => {}
                }
            }
            Err(e) => {
                tracing::error!("reading from reader: {}", e);
                continue;
            }
        }
    }
    loader.close();
}

/// 默认入口：使用桩加载器运行 netflow。
pub async fn netflow_stub(stop: watch::Receiver<bool>) -> Result<()> {
    netflow(stop, Box::new(StubEbpfLoader::new())).await;
    Ok(())
}
