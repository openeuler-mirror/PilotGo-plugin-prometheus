//! HTTP 服务启动与路由组装（对应 `server/router/router.go`）。

use std::net::SocketAddr;

use axum::Router;
use prometheus_common::Result;
use prometheus_config::config;

use crate::router_api::register_apis;
use crate::router_static::register_static_router;
use crate::state::AppState;

/// 启动 HTTP 服务（原 `StartHttpServer`）。
pub async fn start_http_server() -> Result<()> {
    let server = init_router();

    // 对应 `plugin.Client.RegisterHandlers(server)` 与 `plugin.GetTags()`。
    if let Some(client) = prometheus_plugin::get_client() {
        let routes = prometheus_plugin::routes::all_routes().len();
        client.register_handlers(routes)?;
    }
    prometheus_plugin::get_tags();

    let addr: SocketAddr = config()
        .http_addr()
        .parse()
        .map_err(|e: std::net::AddrParseError| prometheus_common::AppError::biz(e.to_string()))?;
    tracing::info!("listening on {}", addr);
    axum::Server::bind(&addr)
        .serve(server.into_make_service())
        .await
        .map_err(|e| prometheus_common::AppError::biz(e.to_string()))?;
    Ok(())
}

/// 构建带状态的 API 路由（原 `initRouter`）。
pub fn build_router(state: AppState) -> Router {
    let router = Router::<AppState>::new();
    let router = register_static_router(router);
    let router = register_apis(router);
    router.with_state(state)
}

/// 使用全局配置状态构建路由（原 `initRouter`）。
pub fn init_router() -> Router {
    build_router(AppState::from_config())
}

/// 使用指定 Prometheus 地址构建路由（测试用）。
pub fn init_router_with_prometheus(prometheus_base: &str) -> Router {
    build_router(AppState::new(prometheus_base))
}
