//! prometheus-common 单元测试。

use crate::pagination::PaginationQ;
use crate::response::ApiResponse;
use crate::time::{date_text_to_unix_millis, unix_millis_to_shanghai};
use crate::validate::{check_duration, check_threshold};

#[test]
fn test_pagination_normalize() {
    let mut q = PaginationQ::new(0, 0);
    q.normalize();
    assert_eq!(q.page, 1);
    assert_eq!(q.page_size, 10);
    assert_eq!(q.offset(), 0);
}

#[test]
fn test_api_response_success() {
    let resp = ApiResponse::success(serde_json::json!({"ok": true}), "done");
    assert_eq!(resp.code, 200);
    assert_eq!(resp.msg, "done");
}
