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
    pub comm: [u8; 16],
    pub opt_family: u16,
    pub _pad_opt: [u8; 2],
    pub opt_c_ip: u32,
    pub _pad_opt_ip: [u8; 12],
    pub rx: u64,
    pub tx: u64,
}

impl BpfTcpMetrics {
    /// 结构体字节大小（与 `binary.Size` 对齐）。
    pub fn encoded_len() -> usize {
        std::mem::size_of::<BpfTcpMetrics>()
    }

    /// 从 ringbuf 原始样本解析事件，长度不足返回 None。
    pub fn parse_from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < std::mem::size_of::<BpfTcpMetrics>() {
            return None;
        }
        // SAFETY: 已校验长度，且结构体为 repr(C) POD。
        Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const BpfTcpMetrics) })
    }

    /// 构造测试事件。
    pub fn sample(pid: u32, c_ip: u32, s_ip: u32, s_port: u16, rx: u64, tx: u64) -> Self {
        Self {
            pid,
            c_ip,
            s_ip,
            s_port,
            rx,
            tx,
            ..Default::default()
        }
    }
}
