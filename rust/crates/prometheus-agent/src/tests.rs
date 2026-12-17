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
