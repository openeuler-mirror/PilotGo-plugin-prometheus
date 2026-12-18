//! 前端路由表与 base 计算（对应 `web/src/router/index.ts`）。
//!
//! 三条路由：`/` → HomeView、`/rule` → ruleList、`/alert` → alertList；
//! 微前端环境使用 `window.__MICRO_APP_BASE_ROUTE__ || '/'`，否则使用 `BASE_URL`。

/// 路由记录（原 `RouteRecordRaw`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteRecord {
    pub path: &'static str,
    pub name: &'static str,
    pub component: &'static str,
}

/// 全部路由（原 `routes` 数组）。
pub fn routes() -> Vec<RouteRecord> {
    vec![
        RouteRecord { path: "/", name: "home", component: "HomeView" },
        RouteRecord { path: "/rule", name: "rule", component: "RuleList" },
        RouteRecord { path: "/alert", name: "alert", component: "AlertList" },
    ]
}

/// 根据路由名查找路由。
pub fn find_route_by_name(name: &str) -> Option<RouteRecord> {
    routes().into_iter().find(|r| r.name == name)
}

/// 根据路径查找路由。
pub fn find_route_by_path(path: &str) -> Option<RouteRecord> {
    routes().into_iter().find(|r| r.path == path)
}

/// 计算路由 base（原 `baseRoute` 逻辑）。
///
