//! 插件客户端。
//!
//! 对应 `server/plugin/client.go` 的全局 `var Client *client.Client`，
//! 以及 `server/main.go` 中 `client.NewClient(...)` 与 `plugin.Client = client`。

use std::sync::{Arc, Mutex, RwLock};

use once_cell::sync::Lazy;
use prometheus_common::{Batch, CmdResult, Result};

use crate::batch::{stub_results, validate_batch};

/// 命令结果回调（对应 Go 的 `func(result []*common.CmdResult)`）。
pub type CommandCallback = Box<dyn Fn(Vec<CmdResult>) + Send + Sync>;

/// 插件客户端（原 `sdk/plugin/client.Client`）。
pub struct Client {
    service_name: String,
    registry_addr: String,
    handlers: RwLock<Vec<String>>,
    tags_callback: Mutex<Option<Box<dyn Fn(Vec<String>) -> Vec<prometheus_common::Tag> + Send + Sync>>>,
}

impl Client {
    /// 创建客户端（原 `client.NewClient(serviceName, registry)`）。
    pub fn new(service_name: &str, registry_addr: &str) -> Self {
        Self {
            service_name: service_name.to_string(),
            registry_addr: registry_addr.to_string(),
            handlers: RwLock::new(Vec::new()),
            tags_callback: Mutex::new(None),
        }
    }

    /// 服务名。
    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    /// 注册中心地址。
    pub fn registry_addr(&self) -> &str {
        &self.registry_addr
    }

