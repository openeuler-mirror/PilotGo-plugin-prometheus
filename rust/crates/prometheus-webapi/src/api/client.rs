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
