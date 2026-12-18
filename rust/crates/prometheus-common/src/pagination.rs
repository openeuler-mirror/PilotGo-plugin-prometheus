//! 分页参数模型。
//!
//! 对应 Go 版 sdk `response.PaginationQ`（`Page` / `PageSize` / `TotalSize` / `Total`）。

use serde::{Deserialize, Serialize};

/// 分页查询参数（原 `response.PaginationQ`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaginationQ {
    /// 当前页码，从 1 开始。
    #[serde(default)]
    pub page: i32,
    /// 每页条数（Go 侧字段 PageSize，前端传 size 时需手动映射）。
    #[serde(default, alias = "size")]
    pub page_size: i32,
    /// 总条数。
    #[serde(default)]
    pub total: i32,
    /// 总大小。
    #[serde(default)]
    pub total_size: i32,
}

impl PaginationQ {
    /// 构造分页参数。
