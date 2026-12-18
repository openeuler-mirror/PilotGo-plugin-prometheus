//! 前端调用的后端接口清单（对应 `web/src/api/prometheus.ts`）。
//!
//! 每个函数返回 [`RequestConfig`]，与 axios 调用一一对应。

use prometheus_model::web_api::{HttpMethod, RequestConfig};

use crate::api::request::build_request;

/// 获取指标列表（原 `getPromRules`）。
pub fn get_prom_rules() -> RequestConfig {
    build_request("/plugin/prometheus/api/targets", HttpMethod::Get, None, None)
}

/// 获取 prometheus 某一时间点的数据（原 `getPromeCurrent`）。
pub fn get_prome_current(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/query", HttpMethod::Get, Some(data), None)
}

/// 获取 prometheus 某一时间段的数据（原 `getPromeRange`）。
pub fn get_prome_range(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/query_range", HttpMethod::Get, Some(data), None)
}

/// 获取监控主机 ip（原 `getMacIp`）。
pub fn get_mac_ip() -> RequestConfig {
    build_request("/plugin_manage/info", HttpMethod::Get, None, None)
}

/// 获取全部配置规则（原 `getRuleList`）。
pub fn get_rule_list(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/ruleQuery", HttpMethod::Get, Some(data), None)
}

/// 添加告警规则（原 `addConfigRule`）。
pub fn add_config_rule(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/ruleAdd", HttpMethod::Post, None, Some(data))
}

/// 编辑告警规则（原 `updateConfigRule`，注意源码 url 前有多余空格）。
pub fn update_config_rule(data: serde_json::Value) -> RequestConfig {
    build_request(" /plugin/prometheus/api/ruleUpdate", HttpMethod::Post, None, Some(data))
}

/// 删除告警规则（原 `delConfigRule`）。
pub fn del_config_rule(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/ruleDelete", HttpMethod::Get, Some(data), None)
}

/// 获取所有监控指标（原 `getMetrics`）。
pub fn get_metrics() -> RequestConfig {
    build_request("/plugin/prometheus/api/ruleMetrics", HttpMethod::Get, None, None)
}

/// 已安装监控组件的主机列表（原 `getExporterList`）。
pub fn get_exporter_list(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/monitorlist", HttpMethod::Get, Some(data), None)
}

/// 获取所有历史告警（原 `getHistoryAlerts`）。
pub fn get_history_alerts(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/alertQuery", HttpMethod::Get, Some(data), None)
}

/// 变更告警状态（原 `updateAlertState`）。
pub fn update_alert_state(data: serde_json::Value) -> RequestConfig {
    build_request("/plugin/prometheus/api/alertUpdateState", HttpMethod::Post, None, Some(data))
}

/// 返回全部前端接口路径（用于校验/文档）。
pub fn all_api_urls() -> Vec<&'static str> {
    vec![
        "/plugin/prometheus/api/targets",
        "/plugin/prometheus/api/query",
        "/plugin/prometheus/api/query_range",
        "/plugin_manage/info",
        "/plugin/prometheus/api/ruleQuery",
        "/plugin/prometheus/api/ruleAdd",
        "/plugin/prometheus/api/ruleUpdate",
        "/plugin/prometheus/api/ruleDelete",
        "/plugin/prometheus/api/ruleMetrics",
        "/plugin/prometheus/api/monitorlist",
        "/plugin/prometheus/api/alertQuery",
        "/plugin/prometheus/api/alertUpdateState",
    ]
}
