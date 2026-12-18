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
    pub fn new(page: i32, page_size: i32) -> Self {
        Self {
            page,
            page_size,
            total: 0,
            total_size: 0,
        }
    }

    /// page_size 小于 1 时回退为 10；page 小于 1 时回退为 1。
    pub fn normalize(&mut self) {
        if self.page_size < 1 {
            self.page_size = 10;
        }
        if self.page < 1 {
            self.page = 1;
        }
    }

    /// 当前页起始偏移量：`(page - 1) * page_size`。
    pub fn offset(&self) -> i32 {
        self.page_size * (self.page - 1)
    }
}
