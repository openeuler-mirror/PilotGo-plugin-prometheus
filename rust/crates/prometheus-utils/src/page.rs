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

    let total = total_count as i64;
    let page_size = page.page_size as i64;
    let current = page.page as i64;
    let num = page_size * (current - 1);
    if num > total {
        return Err(AppError::biz("页码超出"));
    }
    let start = num as usize;
    let end_limit = page_size * current;
    if end_limit > total {
        return Ok(item_list[start..].to_vec());
    }
    if end_limit < num {
        return Err(AppError::biz("读取错误"));
    }
    if end_limit == 0 {
        return Ok(item_list.to_vec());
    }
    let end = end_limit as usize;
    let end = end.min(item_list.len());
    let start = start.min(end);
    Ok(item_list[start..end].to_vec())
}
