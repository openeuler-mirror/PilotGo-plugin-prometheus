//! 静态资源与 SPA 回退路由（对应 `server/router/router.go` 的 `registerStaticRouter`）。
//!
//! 原实现：
//! - `Static("/plugin/prometheus/assets", "../web/dist/assets")`
//! - `StaticFile("/plugin/prometheus", "../web/dist/index.html")`
//! - `NoRoute`：非 `/plugin/prometheus/api` 前缀返回 index.html，否则 404

use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

use crate::state::AppState;

/// 前端构建产物 index.html 路径。
pub const WEB_INDEX_HTML: &str = "../web/dist/index.html";
/// 前端静态资源目录。
pub const WEB_ASSETS_DIR: &str = "../web/dist/assets";
/// API 前缀。
pub const API_PREFIX: &str = "/plugin/prometheus/api";

/// 注册静态路由与 fallback（原 `registerStaticRouter`）。
pub fn register_static_router(router: Router<AppState>) -> Router<AppState> {
    router
        .route("/plugin/prometheus/assets/*path", get(serve_asset))
        .route("/plugin/prometheus", get(serve_index))
        .fallback(no_route)
}

/// 返回 index.html（原 `c.File("../web/dist/index.html")`）。
pub async fn serve_index() -> Response {
    match tokio::fs::read_to_string(WEB_INDEX_HTML).await {
        Ok(html) => (StatusCode::OK, html).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "index.html not found").into_response(),
    }
}

/// 返回静态资源文件。
pub async fn serve_asset(Path(path): Path<String>) -> Response {
