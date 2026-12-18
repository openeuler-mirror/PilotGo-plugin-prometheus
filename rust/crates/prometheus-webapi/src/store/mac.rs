//! 主机 IP store（对应 `web/src/store/mac.ts` 的 `useMacStore`）。
//!
//! 原实现：state `macIp`；getter `newIp` 取冒号前部分；action `setMacIp`。

use std::sync::{Arc, RwLock};

/// 主机 IP store。
#[derive(Debug, Clone, Default)]
pub struct MacStore {
    mac_ip: Arc<RwLock<String>>,
}

impl MacStore {
    /// 创建 store。
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前 macIp。
    pub fn mac_ip(&self) -> String {
