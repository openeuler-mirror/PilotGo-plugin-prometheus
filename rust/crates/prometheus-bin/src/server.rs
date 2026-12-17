//! 服务端启动编排（对应 `server/main.go`）。
//!
//! 顺序：
//! 1. `config.Init()` 加载配置
//! 2. `logger.Init(config.Config().Logopts)` 初始化日志
//! 3. `prometheus.Init(config.Config().HttpServer.Addr)` 检查并初始化 prometheus
//! 4. `db.MysqldbInit(config.Config().Mysql)` 初始化数据库
//! 5. `service.PullAlert()` 拉取告警
//! 6. 注册插件服务（扩展、权限）与客户端
//! 7. `router.StartHttpServer()` 启动 HTTP 服务

use prometheus_common::Result;
use prometheus_plugin::{registry_options_from_config, Client, ServiceRegistrar};

/// 启动服务端（默认配置路径 `./config.yml`）。
pub async fn run_server_default() -> Result<()> {
    run_server("./config.yml").await
}

/// 按指定配置路径启动服务端。
pub async fn run_server(config_path: &str) -> Result<()> {
    println!("hello prometheus");

    if let Err(e) = prometheus_config::init_with_path(config_path) {
        eprintln!("{}", e);
        return Err(e);
    }

    let cfg = prometheus_config::config();
    prometheus_common::logger::init_tracing(cfg.log_level());

    if let Err(e) = prometheus_service::prometheus::prometheusinit::init(cfg.http_addr()) {
        tracing::error!("check prometheus error: {}", e);
        return Err(e);
    }

    if let Err(e) = prometheus_db::mysqldb_init(&cfg.mysql) {
        tracing::error!("mysql db init failed, please check again: {}", e);
        return Err(e);
    }

    if let Err(e) = prometheus_service::alert_pull::pull_alert().await {
        tracing::error!("pull prometheus alerts failed, please check the code: {}", e);
        return Err(e);
    }

    register_plugin(cfg)?;

    prometheus_http::start_http_server().await
}

/// 注册插件扩展/权限/客户端（对应 `registry.NewServiceRegistrar` 与 `client.NewClient`）。
pub fn register_plugin(cfg: &prometheus_config::ServerConfig) -> Result<()> {
    let options = registry_options_from_config(
        cfg,
        prometheus_service::extentions::get_extentions(),
        prometheus_service::permissions::get_permissions(),
    );
    let registrar = ServiceRegistrar::new(options);
    let registry_addr = registrar
        .register()
        .map_err(prometheus_common::AppError::biz)?;

    let client = Client::new(&cfg.etcd.servive_name, &registry_addr);
    prometheus_plugin::set_client(client);
    Ok(())
}
