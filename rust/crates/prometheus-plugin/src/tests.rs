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
    let batch = build_batch(vec!["u1".to_string(), "u2".to_string()]);
    let results = stub_results(&batch, "yum install -y node_exporter");
    assert_eq!(results.len(), 2);
    assert!(results[0].stdout.contains("安装成功"));
}

#[test]
fn test_client_handlers_and_tags() {
    let client = Client::new("prometheus", "127.0.0.1:2379");
    assert_eq!(client.service_name(), "prometheus");
    assert!(client.register_handlers(14).is_ok());
    client.on_get_tags(Box::new(collect_tags_by_uuids));
    let tags = client.collect_tags(vec!["u1".to_string()]);
    assert_eq!(tags.len(), 1);
}

#[test]
fn test_registrar() {
    let options = ServiceRegistryOptions {
