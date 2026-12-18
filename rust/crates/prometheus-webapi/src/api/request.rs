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
        }
    }
}

impl AxiosInstance {
    /// 创建实例（原 `axios.create({...})`）。
    pub fn create() -> Self {
        Self::default()
    }

    /// 请求拦截器：直接返回 config（原 `request.interceptors.request.use(config => config)`）。
    pub fn request_interceptor(&self, config: RequestConfig) -> RequestConfig {
        config
    }

    /// 构造带默认 method 的请求。
    pub fn build(&self, url: &str, method: HttpMethod, params: Option<serde_json::Value>, data: Option<serde_json::Value>) -> RequestConfig {
        RequestConfig {
            url: url.to_string(),
            method: Some(method),
            params,
            data,
        }
    }

    /// 响应拦截器：检查 `code == '401'` 并返回跳转目标。
    pub fn response_interceptor(&self, body: &serde_json::Value) -> Option<String> {
        let code = body.get("code");
        let is_401 = match code {
            Some(serde_json::Value::String(s)) => s == "401",
            Some(serde_json::Value::Number(n)) => n.as_i64() == Some(401),
            _ => false,
        };
        if is_401 {
            Some(self.base_route.clone())
        } else {
            None
        }
    }

    /// 错误状态码拦截器（原 `switch (error.response.status) { case 401: router.push("/home") }`）。
    pub fn error_interceptor(&self, status: u16) -> Option<String> {
        if status == 401 {
            Some(self.base_route.clone())
        } else {
            None
        }
    }
}

/// 快捷构造请求配置。
pub fn build_request(url: &str, method: HttpMethod, params: Option<serde_json::Value>, data: Option<serde_json::Value>) -> RequestConfig {
    AxiosInstance::create().build(url, method, params, data)
}

/// 便捷响应拦截函数。
pub fn response_interceptor(body: &serde_json::Value) -> Option<String> {
    AxiosInstance::create().response_interceptor(body)
}
