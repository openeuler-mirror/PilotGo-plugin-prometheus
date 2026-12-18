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
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/targets", desc: "Prometheus targets 代理" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/alerts", desc: "Prometheus alerts 代理" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/target", desc: "HTTP 服务发现目标" },
    RouteSpec { method: "POST", path: "/plugin/prometheus/api/run", desc: "安装/卸载 exporter" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/monitorlist", desc: "监控目标列表" },
    RouteSpec { method: "POST", path: "/plugin/prometheus/api/ruleAdd", desc: "新增告警规则" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/ruleQuery", desc: "查询告警规则" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/ruleDelete", desc: "删除告警规则" },
    RouteSpec { method: "POST", path: "/plugin/prometheus/api/ruleUpdate", desc: "更新告警规则" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/ruleMetrics", desc: "指标与级别列表" },
    RouteSpec { method: "GET", path: "/plugin/prometheus/api/alertQuery", desc: "告警查询" },
];

/// 额外路由（POST alertUpdateState）。
pub const ALERT_UPDATE_STATE_ROUTE: RouteSpec = RouteSpec {
    method: "POST",
    path: "/plugin/prometheus/api/alertUpdateState",
    desc: "更新告警处理状态",
};

/// 返回全部路由（含 alertUpdateState），供注册与统计使用。
pub fn all_routes() -> Vec<RouteSpec> {
    let mut list = ROUTES.to_vec();
    list.push(ALERT_UPDATE_STATE_ROUTE);
    list
}

/// 生成注册到 plugin client 的路由描述。
pub fn route_signatures() -> Vec<String> {
    all_routes()
        .into_iter()
        .map(|r| format!("{} {}", r.method, r.path))
        .collect()
}
