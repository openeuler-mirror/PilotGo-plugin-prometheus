//! prometheus-plugin 单元测试。

use prometheus_common::Batch;

use crate::batch::{build_batch, stub_results, validate_batch};
use crate::client::Client;
use crate::registry::{ServiceRegistrar, ServiceRegistryOptions};
use crate::routes::{all_routes, route_signatures};
use crate::tags::collect_tags_by_uuids;

#[test]
fn test_batch_validation() {
    let batch = build_batch(vec!["uuid-1".to_string()]);
    assert!(validate_batch(&batch).is_ok());
    assert!(validate_batch(&Batch::default()).is_err());
}

#[test]
fn test_stub_results() {
