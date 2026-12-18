//! 内存分页。
//!
//! 对应 `server/utils/page.go` 的 `DataPaging`：
//! 对已查询出的列表按 PaginationQ 切页，并维护默认页码/页大小。

use prometheus_common::{AppError, PaginationQ, Result};

/// 对列表进行分页（原 `utils.DataPaging`）。
pub fn data_paging<T: Clone>(
    page: &mut PaginationQ,
    item_list: &[T],
    total_count: usize,
) -> Result<Vec<T>> {
    if page.page_size < 1 {
        page.page_size = 10;
    }
    if page.page < 1 {
        page.page = 1;
    }
    if total_count == 0 {
        page.total_size = 0;
    }

