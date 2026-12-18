//! 插件 HTTP 路由元数据。
//!
//! 对应 `server/router/router.go` 中 `plugin.Client.RegisterHandlers(server)` 注册的
//! 路由列表，以及 `server/service/extentions.go` 中扩展 URL 所指向的入口。

/// 路由元数据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteSpec {
    pub method: &'static str,
    pub path: &'static str,
    pub desc: &'static str,
}

/// 全部插件路由定义。
pub const ROUTES: [RouteSpec; 13] = [
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/query", desc: "Prometheus 瞬时查询代理" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/query_range", desc: "Prometheus 区间查询代理" },
