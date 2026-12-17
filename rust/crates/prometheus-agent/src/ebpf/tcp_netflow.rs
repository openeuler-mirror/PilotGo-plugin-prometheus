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

