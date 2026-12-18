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
