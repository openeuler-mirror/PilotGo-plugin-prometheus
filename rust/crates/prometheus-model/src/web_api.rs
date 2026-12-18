//! 前端 API 请求配置与响应封装模型。
//!
//! 对应 `web/src/api/request.ts`（axios 配置与拦截器行为）与
//! `web/src/api/prometheus.ts`（各接口路径与请求方法）。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// HTTP 方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HttpMethod {
    Get,
    Post,
}

impl HttpMethod {
    /// 方法名（大写）。
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
        }
    }
}

/// 请求配置（对应 axios `request({url, method, params, data})`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RequestConfig {
    pub url: String,
    pub method: Option<HttpMethod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// axios 实例默认配置（原 `axios.create({...})`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxiosDefaults {
    #[serde(rename = "baseURL")]
    pub base_url: String,
    pub timeout: u64,
    pub headers: RequestHeaders,
}

impl Default for AxiosDefaults {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            timeout: 5000,
            headers: RequestHeaders {
                content_type: "application/json".to_string(),
                token: String::new(),
                x_requested_with: "XMLHttpRequest".to_string(),
            },
        }
    }
}

/// 默认请求头。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestHeaders {
    #[serde(rename = "Content-Type")]
    pub content_type: String,
    #[serde(rename = "token")]
    pub token: String,
    #[serde(rename = "X-Requested-With")]
    pub x_requested_with: String,
}

/// 后端统一响应包装（前端读取 `res.data.code/msg/data/total`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebApiResponse<T> {
    #[serde(default)]
    pub code: i32,
    #[serde(default)]
    pub msg: String,
    #[serde(default)]
    pub data: Option<T>,
    #[serde(default)]
    pub total: Option<i64>,
}
