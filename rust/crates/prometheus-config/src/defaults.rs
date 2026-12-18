//! 配置缺省值。
//!
//! 当 `config.yml` 缺少字段时填充的默认值，保证与 Go 版常见部署情况一致。

use crate::server_config::ServerConfig;

/// 默认 Prometheus 地址。
pub const DEFAULT_PROMETHEUS_ADDR: &str = "127.0.0.1:9090";
/// 默认插件 HTTP 监听地址。
pub const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:8090";

impl ServerConfig {
    /// 为缺失字段填充默认值。
    pub fn apply_defaults(&mut self) {
        if self.prometheus_server.addr.is_empty() {
            self.prometheus_server.addr = DEFAULT_PROMETHEUS_ADDR.to_string();
        }
        if self.http_server.addr.is_empty() {
            self.http_server.addr = DEFAULT_HTTP_ADDR.to_string();
        }
        if self.mysql.host_name.is_empty() {
            self.mysql.host_name = "127.0.0.1".to_string();
        }
        if self.mysql.port == 0 {
            self.mysql.port = 3306;
        }
        if self.mysql.user_name.is_empty() {
            self.mysql.user_name = "root".to_string();
        }
        if self.mysql.data_base.is_empty() {
            self.mysql.data_base = "prometheus".to_string();
        }
        if self.etcd.servive_name.is_empty() {
            self.etcd.servive_name = "prometheus".to_string();
        }
        if self.etcd.version.is_empty() {
            self.etcd.version = "0.0.1".to_string();
        }
        if self.etcd.menu_name.is_empty() {
            self.etcd.menu_name = "监控".to_string();
        }
    }
}
