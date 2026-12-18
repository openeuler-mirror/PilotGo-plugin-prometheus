//! agent 可执行入口（对应 `agent/probes/network/main.go`）。
//!
//! 启动流程：初始化全局管理器 → 启动流量统计协程 → 进入 eBPF 事件循环。

use prometheus_agent::ebpf::bpf_load::StubEbpfLoader;
use prometheus_agent::ebpf::tcp_netflow::netflow;
use prometheus_agent::flow::flowdata::tcp_net_flow;
use prometheus_agent::global::meta::init_proc_tcp_manager;
use prometheus_agent::signal::{create_stop_channel, is_stopped, wait_for_signal};

#[tokio::main]
async fn main() {
    prometheus_common::logger::init_tracing("info");

    let (stop_tx, stop_rx) = create_stop_channel();
    init_proc_tcp_manager();

    let flow_stop = stop_rx.clone();
    tokio::spawn(async move {
        tcp_net_flow(flow_stop).await;
    });

    let signal_tx = stop_tx.clone();
    tokio::spawn(async move {
        wait_for_signal(signal_tx).await;
    });

    let loader = Box::new(StubEbpfLoader::new());
    netflow(stop_rx, loader).await;

    if is_stopped(&stop_rx) {
        tracing::info!("agent stopped");
    }
}
