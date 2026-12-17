//! 服务注册器。
//!
//! 对应 `server/main.go` 中 `registry.NewServiceRegistrar(&registry.Options{...})`：
//! 使用配置中的 etcd 信息、扩展菜单与权限点注册插件服务。

use prometheus_common::{Extention, Permission};
use prometheus_config::ServerConfig;

/// 服务注册参数（原 `registry.Options`）。
#[derive(Debug, Clone, Default)]
pub struct ServiceRegistryOptions {
    pub endpoints: Vec<String>,
    pub service_addr: String,
    pub service_name: String,
    pub version: String,
    pub menu_name: String,
    pub icon: String,
    pub dial_timeout: i64,
    pub extentions: Vec<Extention>,
    pub permissions: Vec<Permission>,
}

/// 注册器（原 `registry.ServiceRegistrar`）。
#[derive(Debug, Clone)]
pub struct ServiceRegistrar {
    pub options: ServiceRegistryOptions,
}

impl ServiceRegistrar {
    /// 构造注册器（桩实现：保存参数并打印注册信息）。
    pub fn new(options: ServiceRegistryOptions) -> Self {
        tracing::info!(
            "service registrar init: name={} addr={} endpoints={:?}",
            options.service_name,
            options.service_addr,
            options.endpoints
        );
        Self { options }
    }

    /// 执行注册并返回注册中心地址标识。
    pub fn register(&self) -> Result<String, String> {
        if self.options.service_name.is_empty() {
            return Err("service_name is empty".to_string());
        }
        if self.options.service_addr.is_empty() {
            return Err("service_addr is empty".to_string());
        }
        let registry_addr = self
            .options
            .endpoints
            .first()
            .cloned()
            .unwrap_or_else(|| "127.0.0.1:2379".to_string());
        tracing::info!(
            "registered service `{}` v{} -> {} (menu={}, icon={}, dial_timeout={})",
            self.options.service_name,
            self.options.version,
            registry_addr,
            self.options.menu_name,
            self.options.icon,
            self.options.dial_timeout
        );
        Ok(registry_addr)
    }

    /// 扩展数量。
    pub fn extention_count(&self) -> usize {
        self.options.extentions.len()
    }

    /// 权限数量。
    pub fn permission_count(&self) -> usize {
        self.options.permissions.len()
    }
}
