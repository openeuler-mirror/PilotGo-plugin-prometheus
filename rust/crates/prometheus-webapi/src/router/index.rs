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
/// - 微前端环境：`micro_app_base_route` 非空取之，否则 `/`
/// - 普通环境：`base_url`（对应 `import.meta.env.BASE_URL`）
pub fn build_base_route(is_micro_app: bool, micro_app_base_route: Option<&str>, base_url: &str) -> String {
    if is_micro_app {
        match micro_app_base_route {
            Some(route) if !route.is_empty() => route.to_string(),
            _ => "/".to_string(),
        }
    } else {
        base_url.to_string()
    }
}

/// 路由实例描述（原 `createRouter({history, routes})`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebRouter {
    pub base: String,
    pub records: Vec<RouteRecord>,
}

impl WebRouter {
    /// 解析当前 path 对应的记录。
    pub fn resolve(&self, path: &str) -> Option<RouteRecord> {
        self.records.iter().find(|r| r.path == path).cloned()
    }
}

/// 创建路由（原 `createRouter` + `createWebHistory(baseRoute)`）。
pub fn create_router(base: &str) -> WebRouter {
    WebRouter {
        base: base.to_string(),
        records: routes(),
    }
}
