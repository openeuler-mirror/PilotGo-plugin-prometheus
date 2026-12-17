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
}

impl BpfObjects {
    /// 构造对象集合。
    pub fn new() -> Self {
        let specs = bpf_specs();
        Self {
            programs: specs.programs.iter().map(|p| p.name.to_string()).collect(),
            maps: specs.maps.iter().map(|m| m.name.to_string()).collect(),
            closed: AtomicBool::new(false),
        }
    }

    /// 是否已关闭。
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// 关闭全部程序与 map（原 `(*bpfObjects).Close`）。
    pub fn close(&self) -> Result<()> {
        if self.closed.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        tracing::info!(
            "closed bpf objects: {} programs, {} maps",
            self.programs.len(),
            self.maps.len()
        );
        Ok(())
    }
}

/// 加载 BPF 规格（原 `loadBpf`）。
pub fn load_bpf() -> Result<BpfSpecs> {
    let specs = bpf_specs();
    if specs.programs.is_empty() {
        return Err(AppError::biz("can't load bpf: empty spec"));
    }
    Ok(specs)
}

/// 加载 BPF 对象（原 `loadBpfObjects`）。
pub fn load_bpf_objects() -> Result<BpfObjects> {
    let _spec = load_bpf()?;
    Ok(BpfObjects::new())
}

/// 聚合关闭多个可关闭项（原 `_BpfClose`）。
pub fn bpf_close_all<K: Fn(&str) -> Result<()>>(
    names: &[&str],
    closer: K,
) -> Result<()> {
    for name in names {
        closer(name)?;
    }
    Ok(())
}

/// 默认桩加载器：不加载真实 BPF，轮询返回空事件。
pub struct StubEbpfLoader {
    closed: AtomicBool,
    objects: BpfObjects,
}

impl StubEbpfLoader {
    /// 构造桩加载器。
    pub fn new() -> Self {
        Self {
            closed: AtomicBool::new(false),
            objects: BpfObjects::new(),
        }
    }

    /// 读取已加载对象。
    pub fn objects(&self) -> &BpfObjects {
        &self.objects
    }
}

impl Default for StubEbpfLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// eBPF 加载器接口（原 `Netflow` 中 rlimit/link/ringbuf 操作抽象）。
pub trait EbpfLoader: Send {
    /// 移除 memlock 限制（对应 `rlimit.RemoveMemlock`）。
    fn remove_memlock(&self) -> Result<()> {
        Ok(())
    }

    /// 轮询下一条事件；`Ok(None)` 表示暂无事件。
    fn poll_event(&mut self) -> Result<Option<BpfTcpMetrics>>;

    /// 关闭 loader（对应 `defer objList.Close()` 与 `rd.Close()`）。
    fn close(&mut self);
}

impl EbpfLoader for StubEbpfLoader {
    fn remove_memlock(&self) -> Result<()> {
        tracing::info!("stub: skip rlimit.RemoveMemlock (attach aya loader for real eBPF)");
        Ok(())
    }

    fn poll_event(&mut self) -> Result<Option<BpfTcpMetrics>> {
        if self.closed.load(Ordering::SeqCst) {
            return Ok(None);
        }
        Ok(None)
    }

    fn close(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        let _ = self.objects.close();
    }
}
