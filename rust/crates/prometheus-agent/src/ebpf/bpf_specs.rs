//! bpf2go 生成的程序/映射名册。
//!
//! 对应 `agent/probes/network/src/bpf_bpfel.go` 中：
//! - `bpfProgramSpecs`（9 个程序）
//! - `bpfMapSpecs`（tcp_link_map / tcp_output）
//! - `bpfSpecs` 聚合结构

/// 程序名：raw tracepoint。
pub const PROG_BPF_RAW_TRACE_TCP_DESTROY_SOCK: &str = "bpf_raw_trace_tcp_destroy_sock";
/// 程序名：tracepoint。
pub const PROG_BPF_TRACE_TCP_DESTROY_SOCK_FUNC: &str = "bpf_trace_tcp_destroy_sock_func";
/// 程序名：inet_csk_accept 返回。
pub const PROG_INET_CSK_ACCEPT_EXIT: &str = "inet_csk_accept_exit";
/// 程序名：tcp_cleanup_rbuf。
pub const PROG_TCP_CLEANUP_RBUF: &str = "tcp_cleanup_rbuf";
/// 程序名：tcp_sendmsg。
pub const PROG_TCP_SENDMSG: &str = "tcp_sendmsg";
/// 程序名：tcp_sendmsg 返回。
pub const PROG_TCP_SENDMSG_EXIT: &str = "tcp_sendmsg_exit";
/// 程序名：tcp_set_state。
pub const PROG_TCP_SET_STATE: &str = "tcp_set_state";
/// 程序名：tcp_v4_connect。
pub const PROG_TCP_V4_CONNECT: &str = "tcp_v4_connect";
/// 程序名：tcp_v4_destroy_sock。
pub const PROG_TCP_V4_DESTROY_SOCK: &str = "tcp_v4_destroy_sock";

/// map 名：连接跟踪表。
pub const MAP_TCP_LINK_MAP: &str = "tcp_link_map";
/// map 名：ringbuf 输出。
pub const MAP_TCP_OUTPUT: &str = "tcp_output";

/// 程序规格（原 `bpfProgramSpecs` 的纯 Rust 描述）。
#[derive(Debug, Clone)]
pub struct ProgramSpec {
    pub name: &'static str,
    pub attached: bool,
}

/// 映射规格（原 `bpfMapSpecs`）。
#[derive(Debug, Clone)]
pub struct MapSpec {
    pub name: &'static str,
    pub map_type: &'static str,
}

/// 完整 BPF 规格（原 `bpfSpecs`：组合程序与映射）。
#[derive(Debug, Clone)]
pub struct BpfSpecs {
    pub programs: Vec<ProgramSpec>,
    pub maps: Vec<MapSpec>,
}

/// 返回全部程序名。
pub fn bpf_program_names() -> Vec<&'static str> {
    vec![
        PROG_BPF_RAW_TRACE_TCP_DESTROY_SOCK,
        PROG_BPF_TRACE_TCP_DESTROY_SOCK_FUNC,
        PROG_INET_CSK_ACCEPT_EXIT,
        PROG_TCP_CLEANUP_RBUF,
        PROG_TCP_SENDMSG,
        PROG_TCP_SENDMSG_EXIT,
        PROG_TCP_SET_STATE,
        PROG_TCP_V4_CONNECT,
        PROG_TCP_V4_DESTROY_SOCK,
    ]
}

/// 返回全部 map 名。
pub fn bpf_map_names() -> Vec<&'static str> {
    vec![MAP_TCP_LINK_MAP, MAP_TCP_OUTPUT]
}

/// 构造程序/映射规格。
pub fn bpf_specs() -> BpfSpecs {
    BpfSpecs {
        programs: bpf_program_names()
            .into_iter()
            .map(|name| ProgramSpec {
                name,
                attached: false,
            })
            .collect(),
        maps: vec![
            MapSpec {
                name: MAP_TCP_LINK_MAP,
                map_type: "hash",
            },
            MapSpec {
                name: MAP_TCP_OUTPUT,
                map_type: "ringbuf",
            },
        ],
    }
}

/// kprobe 挂载点列表（对应 `Netflow` 中的 link.Kprobe/Kretprobe 调用）。
pub fn kprobe_targets() -> Vec<(&'static str, &'static str)> {
    vec![
        ("kprobe", "tcp_v4_connect"),
        ("kretprobe", "inet_csk_accept"),
        ("kprobe", "tcp_sendmsg"),
        ("kretprobe", "tcp_sendmsg"),
        ("kprobe", "tcp_cleanup_rbuf"),
        ("kprobe", "tcp_v4_destroy_sock"),
        ("tracepoint", "tcp:tcp_destroy_sock"),
        ("raw_tracepoint", "tcp_destroy_sock"),
    ]
}
