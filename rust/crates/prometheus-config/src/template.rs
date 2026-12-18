//! `config.yml.templete` 模板内容与渲染。
//!
//! 原仓库 `server/config.yml.templete` 为部署示例配置，这里以常量字符串保留，
//! 并提供按参数替换的渲染函数供初始化流程使用。

/// 原始 `config.yml.templete` 内容。
pub const CONFIG_YML_TEMPLATE: &str = r#"prometheus_server:
  addr: 127.0.0.1:9090
http_server:
  addr: 0.0.0.0:8090
log:
  level: info
  path: ./log
mysql:
  host: 127.0.0.1
  port: 3306
  user: root
  password: 123456
  database: prometheus
etcd:
  endpoints:
    - 127.0.0.1:2379
  service_name: prometheus
  version: 0.0.1
  dialTimeout: 5
  menu_name: 监控
  icon: icon-monitor
"#;

/// 模板渲染参数。
#[derive(Debug, Clone)]
pub struct ConfigTemplateParams {
    pub prometheus_addr: String,
    pub http_addr: String,
    pub mysql_host: String,
    pub mysql_port: i32,
    pub mysql_user: String,
    pub mysql_password: String,
    pub mysql_database: String,
    pub etcd_endpoint: String,
}

impl Default for ConfigTemplateParams {
    fn default() -> Self {
        Self {
            prometheus_addr: "127.0.0.1:9090".to_string(),
            http_addr: "0.0.0.0:8090".to_string(),
            mysql_host: "127.0.0.1".to_string(),
            mysql_port: 3306,
            mysql_user: "root".to_string(),
            mysql_password: "123456".to_string(),
            mysql_database: "prometheus".to_string(),
            etcd_endpoint: "127.0.0.1:2379".to_string(),
        }
    }
}

/// 渲染配置模板文本。
pub fn render_config_template(params: &ConfigTemplateParams) -> String {
    format!(
        "prometheus_server:\n  addr: {}\nhttp_server:\n  addr: {}\nlog:\n  level: info\n  path: ./log\nmysql:\n  host: {}\n  port: {}\n  user: {}\n  password: {}\n  database: {}\netcd:\n  endpoints:\n    - {}\n  service_name: prometheus\n  version: 0.0.1\n  dialTimeout: 5\n  menu_name: 监控\n  icon: icon-monitor\n",
        params.prometheus_addr,
        params.http_addr,
        params.mysql_host,
        params.mysql_port,
        params.mysql_user,
        params.mysql_password,
        params.mysql_database,
        params.etcd_endpoint
    )
}
