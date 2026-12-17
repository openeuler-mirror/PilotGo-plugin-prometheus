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
