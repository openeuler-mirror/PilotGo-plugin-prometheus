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

#[test]
fn test_unix_millis_to_shanghai() {
    // 2024-01-01 00:00:00 UTC == 2024-01-01 08:00:00 +08:00
    let text = unix_millis_to_shanghai("1704067200000").unwrap();
    assert_eq!(text, "2024-01-01 08:00:00");
}

#[test]
fn test_date_text_to_unix_millis() {
    let millis = date_text_to_unix_millis("2024-01-01");
    assert!(millis > 0);
}

#[test]
fn test_validation_helpers() {
    assert!(check_threshold("50").is_ok());
    assert!(check_threshold("101").is_err());
    assert!(check_duration("15").is_ok());
    assert!(check_duration("-1").is_err());
}
