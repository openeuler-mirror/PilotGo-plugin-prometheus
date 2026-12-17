//! 内存仓储：对应原 MySQL 中的四张表。
//!
//! 使用 `once_cell::sync::Lazy` + `RwLock`（兼容 rustc 1.66），
//! 替代 Go 中全局 `db.MySQL *gorm.DB`。

use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, RwLock};

use once_cell::sync::Lazy;
use prometheus_model::{Alert, PrometheusTarget, Rule};

/// 全局仓储单例（原 `db.MySQL`）。
static MYSQL: Lazy<Arc<Store>> = Lazy::new(|| Arc::new(Store::new()));

/// 内存仓储。
#[derive(Default)]
pub struct Store {
    /// 表 `alert`。
    pub alerts: RwLock<Vec<Alert>>,
    /// 表 `rule`（内嵌 alert_targets，等价级联的 rule_target 表）。
    pub rules: RwLock<Vec<Rule>>,
    /// 表 `prometheus_target`。
    pub targets: RwLock<Vec<PrometheusTarget>>,
    alert_seq: AtomicI32,
    rule_seq: AtomicI32,
    target_seq: AtomicU32,
}

impl Store {
    /// 创建空仓储。
    pub fn new() -> Self {
        Self::default()
    }

    /// 下一个 alert 自增 id。
    pub fn next_alert_id(&self) -> i32 {
        self.alert_seq.fetch_add(1, Ordering::SeqCst) + 1
    }

