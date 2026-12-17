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
            .map(|m| m.len())
            .unwrap_or(0)
    }
}

/// 全局管理器单例（原 `var Global_ProcTcpManager *ProcTcpManager`）。
///
/// 为兼容 rustc 1.66，这里使用内部锁 + 泄漏的静态管理器实现等价全局访问，
/// 返回 `&'static ProcTcpManager` 以便与 Go 侧指针语义保持一致。
static GLOBAL_MANAGER: GlobalManagerHolder = GlobalManagerHolder {
    inner: RwLock::new(None),
};

struct GlobalManagerHolder {
    inner: RwLock<Option<&'static ProcTcpManager>>,
}

/// 初始化全局管理器（原 `InitProcTcpManger`）。
pub fn init_proc_tcp_manager() {
    let manager = Box::leak(Box::new(ProcTcpManager::new()));
    if let Ok(mut guard) = GLOBAL_MANAGER.inner.write() {
        *guard = Some(manager);
    }
}

/// 获取全局管理器（未初始化时自动初始化）。
///
/// 返回静态引用，内部字段通过 `RwLock` 保护，可安全并发访问。
pub fn global_proc_tcp_manager() -> &'static ProcTcpManager {
    if let Ok(guard) = GLOBAL_MANAGER.inner.read() {
        if let Some(m) = *guard {
            return m;
        }
    }
    let manager = Box::leak(Box::new(ProcTcpManager::new()));
    if let Ok(mut guard) = GLOBAL_MANAGER.inner.write() {
        *guard = Some(manager);
    }
    manager
}
