//! axios 实例与拦截器行为（对应 `web/src/api/request.ts`）。
//!
//! 原始配置：`baseURL: ''`、`timeout: 5000`、
//! headers: `Content-Type: application/json`、`token: ''`、`X-Requested-With: XMLHttpRequest`；
//! 响应拦截器：`response.data.code == '401'` 时跳转 `/home`；错误响应 401 同样跳转 `/home`。

use prometheus_model::web_api::{AxiosDefaults, HttpMethod, RequestConfig};

/// axios 实例等价物。
#[derive(Debug, Clone)]
pub struct AxiosInstance {
    pub defaults: AxiosDefaults,
    pub base_route: String,
}

impl Default for AxiosInstance {
    fn default() -> Self {
        Self {
            defaults: AxiosDefaults::default(),
            base_route: "/home".to_string(),
