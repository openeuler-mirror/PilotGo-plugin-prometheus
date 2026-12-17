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
