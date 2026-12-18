//! API 客户端抽象。
//!
//! 对应 `web/src/api/request.ts` 中 axios 实例的请求发送逻辑；
//! 由于前端接口均由同源后端提供，这里抽象为可替换的 [`ApiClient`] trait。

use prometheus_common::{AppError, Result};
use prometheus_model::web_api::{HttpMethod, RequestConfig};

/// 接口端点定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Endpoint {
    pub url: &'static str,
    pub method: HttpMethod,
}

impl Endpoint {
    /// 转为请求配置。
    pub fn to_request(&self) -> RequestConfig {
        RequestConfig {
            url: self.url.to_string(),
            method: Some(self.method),
            params: None,
            data: None,
        }
    }
}

/// API 客户端 trait。
pub trait ApiClient: Send + Sync {
    /// 发送 GET 请求并返回 JSON 文本。
    fn get(&self, url: &str, params: Option<&serde_json::Value>) -> Result<serde_json::Value>;
    /// 发送 POST 请求并返回 JSON 文本。
