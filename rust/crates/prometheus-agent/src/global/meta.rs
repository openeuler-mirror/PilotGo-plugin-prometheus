//! TCP 指标全局管理器。
//!
//! 对应 `agent/probes/network/global/meta.go`：
//! `TcpMetrics` / `ProcTcpMetrics` / `ProcTcpFlow` / `ProcTcpManager`
//! 以及 `Global_ProcTcpManager` 与 `InitProcTcpManger`。

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

/// 单条 TCP 连接的指标（原 `TcpMetrics`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TcpMetrics {
    pub pid: u32,
    pub s_ip: String,
    pub s_port: u16,
    /// 客户端地址集合，key: "ip:port"（原 `Clients_addr_map sync.Map`）。
    pub clients_addr_map: HashSet<String>,
    pub family: u16,
    pub role: String,
    pub comm: String,
    pub opt_family: u16,
    pub opt_c_ip: u32,
    pub rx: u64,
    pub tx: u64,
}

/// 进程级指标快照（原 `ProcTcpMetrics`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcTcpMetrics {
    pub tcp_metrics: TcpMetrics,
    /// 上次采样 RX 字节数。
    pub rx_latest: u64,
    /// 上次采样 TX 字节数。
    pub tx_latest: u64,
}

/// 进程级流量速率（原 `ProcTcpFlow`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcTcpFlow {
    pub tcp_metrics: TcpMetrics,
    /// byte/s
    pub rx_flow: u64,
    /// byte/s
    pub tx_flow: u64,
}

/// 全局 TCP 管理器（原 `ProcTcpManager`）。
#[derive(Debug, Default)]
pub struct ProcTcpManager {
    pub proc_tcp_metrics_map: RwLock<HashMap<u32, ProcTcpMetrics>>,
    pub proc_tcp_flow_map: RwLock<HashMap<u32, ProcTcpFlow>>,
}

impl ProcTcpManager {
    /// 构造空管理器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 已追踪进程数量。
    pub fn tracked_pids(&self) -> usize {
        self.proc_tcp_metrics_map
            .read()
