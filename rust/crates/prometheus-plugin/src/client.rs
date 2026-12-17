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

    /// 注册 HTTP handler（原 `plugin.Client.RegisterHandlers(server)`）。
    pub fn register_handlers(&self, route_count: usize) -> Result<()> {
        let mut handlers = self.handlers.write().unwrap();
        handlers.clear();
        handlers.push(format!("handlers:{}", route_count));
        tracing::info!(
            "plugin `{}` register {} handlers on {}",
            self.service_name,
            route_count,
            self.registry_addr
        );
        Ok(())
    }

    /// 注册 tag 回调（原 `Client.OnGetTags(tag_cb)`）。
    pub fn on_get_tags(
        &self,
        callback: Box<dyn Fn(Vec<String>) -> Vec<prometheus_common::Tag> + Send + Sync>,
    ) {
        let mut guard = self.tags_callback.lock().unwrap();
        *guard = Some(callback);
    }

    /// 调用已注册的 tag 回调。
    pub fn collect_tags(&self, uuids: Vec<String>) -> Vec<prometheus_common::Tag> {
        let guard = self.tags_callback.lock().unwrap();
        match guard.as_ref() {
            Some(cb) => cb(uuids),
            None => Vec::new(),
        }
    }

    /// 异步下发批量命令（原 `plugin.Client.RunCommandAsync`）。
    ///
    /// 桩实现：立即生成模拟结果并触发回调。
    pub fn run_command_async(
        &self,
        batch: &Batch,
        command: &str,
        callback: CommandCallback,
    ) -> Result<()> {
        validate_batch(batch).map_err(prometheus_common::AppError::biz)?;
        let results = stub_results(batch, command);
        tracing::info!(
            "run command async on {} machines: {}",
            results.len(),
            command
        );
        callback(results);
        Ok(())
    }
}

/// 全局客户端（原 `plugin.Client`）。
static CLIENT: Lazy<RwLock<Option<Arc<Client>>>> = Lazy::new(|| RwLock::new(None));

/// 设置全局客户端（原 `plugin.Client = client`）。
pub fn set_client(client: Client) {
    if let Ok(mut guard) = CLIENT.write() {
        *guard = Some(Arc::new(client));
    }
}

/// 获取全局客户端（原 `plugin.Client` 解引用）。
pub fn client() -> Option<Arc<Client>> {
    CLIENT.read().ok().and_then(|g| g.clone())
}

/// 同 [`client`]，语义化别名。
pub fn get_client() -> Option<Arc<Client>> {
    client()
}

/// 调用全局客户端下发命令。
pub fn run_command_async(
    batch: &Batch,
    command: &str,
    callback: CommandCallback,
) -> Result<()> {
    match client() {
        Some(c) => c.run_command_async(batch, command, callback),
        None => Err(prometheus_common::AppError::biz("plugin client not initialized")),
    }
}
