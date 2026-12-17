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
