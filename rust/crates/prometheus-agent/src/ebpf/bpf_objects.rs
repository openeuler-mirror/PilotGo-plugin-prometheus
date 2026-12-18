//! bpf2go 生成的用户态事件结构。
//!
//! 对应 `agent/probes/network/src/bpf_bpfel.go` 的 `type bpfTcpMetrics struct`。
//! 字段与 C 端 `struct tcp_metrics` 保持相同顺序，使用 `#[repr(C)]` 保证布局。

/// eBPF ringbuf 事件（原 `bpfTcpMetrics`）。
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BpfTcpMetrics {
    pub pid: u32,
    pub c_ip: u32,
    /// 原结构体中的 12 字节对齐填充（IPv6 union 保留区）。
    pub _pad_c: [u8; 12],
    pub s_ip: u32,
    pub _pad_s: [u8; 12],
    pub s_port: u16,
    pub c_port: u16,
    pub family: u16,
    pub role: u16,
