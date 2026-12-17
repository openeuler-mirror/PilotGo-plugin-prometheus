//! 统一 HTTP 响应结构。
//!
//! 对应 Go 版 sdk `response.Success` / `response.Fail` / `response.DataPagination`。
//! 前端判断字段为 `code == 200`，并读取 `data` / `msg` / `total`。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 通用响应体。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse {
    pub code: i32,
    pub msg: String,
    #[serde(default)]
    pub data: Value,
    #[serde(default)]
    pub total: i64,
}

impl ApiResponse {
    /// 成功响应（原 `response.Success`）。
    pub fn success(data: Value, msg: &str) -> Self {
        Self {
            code: 200,
            msg: msg.to_string(),
            data,
            total: 0,
        }
    }

    /// 失败响应（原 `response.Fail`）。
    pub fn fail(msg: &str) -> Self {
        Self {
            code: 500,
            msg: msg.to_string(),
            data: Value::Null,
            total: 0,
        }
    }

    /// 分页响应（原 `response.DataPagination`）。
    pub fn pagination(data: Value, total: i64, msg: &str) -> Self {
        Self {
            code: 200,
            msg: msg.to_string(),
            data,
            total,
        }
    }
}

/// 分页响应专用结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse {
    pub code: i32,
    pub msg: String,
    pub data: Value,
    pub total: i64,
    #[serde(default)]
    pub page: i32,
    #[serde(default)]
    pub page_size: i32,
}

impl PaginatedResponse {
    /// 构造分页返回。
    pub fn new(data: Value, total: i64, page: i32, page_size: i32) -> Self {
        Self {
            code: 200,
            msg: "success".to_string(),
            data,
            total,
            page,
            page_size,
        }
    }
}
