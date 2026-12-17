//! prometheus-agent 单元测试。

use crate::ebpf::bpf_load::{load_bpf_objects, BpfObjects, StubEbpfLoader};
use crate::ebpf::bpf_objects::BpfTcpMetrics;
use crate::ebpf::bpf_specs::{bpf_map_names, bpf_program_names, kprobe_targets};
use crate::ebpf::tcp_netflow::{add_proc_tcp, comm_to_string, role_name};
use crate::flow::flowdata::compute_flow_for_pid;
use crate::global::meta::{global_proc_tcp_manager, init_proc_tcp_manager};
use crate::global::tools::int_to_ip;

#[test]
fn test_bpf_specs() {
    assert_eq!(bpf_program_names().len(), 9);
    assert_eq!(bpf_map_names().len(), 2);
    assert_eq!(kprobe_targets().len(), 8);
    assert!(load_bpf_objects().is_ok());
    let objects = BpfObjects::new();
    assert!(objects.close().is_ok());
    assert!(objects.is_closed());
}

#[test]
fn test_tools_and_role() {
    assert_eq!(int_to_ip(u32::from_ne_bytes([127, 0, 0, 1])), "127.0.0.1");
    assert_eq!(role_name(0), "server");
    assert_eq!(role_name(1), "client");
    let mut comm = [0u8; 16];
    comm[0] = b'n';
    comm[1] = b'g';
    assert_eq!(comm_to_string(&comm), "ng");
}

#[test]
fn test_add_proc_tcp_and_flow() {
    init_proc_tcp_manager();
    let mut bpf = BpfTcpMetrics::sample(
        42,
        u32::from_ne_bytes([10, 0, 0, 1]),
        u32::from_ne_bytes([10, 0, 0, 2]),
        80,
        1000,
        2000,
    );
    bpf.role = 1;
    let metrics = add_proc_tcp(&bpf);
    assert_eq!(metrics.pid, 42);
    assert_eq!(metrics.s_ip, "10.0.0.2");
    assert_eq!(metrics.tx, 2000);

    let second = add_proc_tcp(&bpf);
    assert_eq!(second.tx, 4000);

    let flow = compute_flow_for_pid(42).unwrap();
    assert_eq!(flow.0, 4000);
    assert_eq!(global_proc_tcp_manager().tracked_pids(), 1);
}

#[test]
fn test_bpf_metrics_parse() {
    let sample = BpfTcpMetrics::sample(1, 2, 3, 4, 5, 6);
    let bytes = unsafe {
        std::slice::from_raw_parts(
            &sample as *const BpfTcpMetrics as *const u8,
            std::mem::size_of::<BpfTcpMetrics>(),
        )
    };
    let parsed = BpfTcpMetrics::parse_from_bytes(bytes).unwrap();
    assert_eq!(parsed.pid, 1);
    assert!(BpfTcpMetrics::parse_from_bytes(&[0u8; 4]).is_none());
    let loader = StubEbpfLoader::new();
    assert!(loader.remove_memlock().is_ok());
}
