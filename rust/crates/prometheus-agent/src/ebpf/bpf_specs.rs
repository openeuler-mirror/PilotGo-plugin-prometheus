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
