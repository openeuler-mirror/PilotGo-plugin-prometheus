//! BPF 对象加载与生命周期管理。
//!
//! 对应 `agent/probes/network/src/bpf_bpfel.go`：
//! - `loadBpf` / `loadBpfObjects`
//! - `bpfObjects` / `bpfPrograms` / `bpfMaps` 的 `Close`
//! - `_BpfClose` 聚合关闭
//! - `//go:embed bpf_bpfel.o`（以常量长度表示嵌入对象）

use std::sync::atomic::{AtomicBool, Ordering};

use prometheus_common::{AppError, Result};

use crate::ebpf::bpf_objects::BpfTcpMetrics;
use crate::ebpf::bpf_specs::{bpf_specs, BpfSpecs};

/// 嵌入的 BPF 对象字节数（原 `//go:embed bpf_bpfel.o` 文件大小占位）。
pub const BPF_OBJECT_BYTES_LEN: usize = 0;

/// 已加载对象集合（原 `bpfObjects`，内嵌 programs + maps）。
#[derive(Debug, Default)]
pub struct BpfObjects {
    pub programs: Vec<String>,
    pub maps: Vec<String>,
    closed: AtomicBool,
