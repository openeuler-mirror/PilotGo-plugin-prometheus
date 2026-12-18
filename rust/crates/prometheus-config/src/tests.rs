//! prometheus-config 单元测试。

use crate::loader::{parse_config_bytes, parse_config_str};
use crate::template::{render_config_template, ConfigTemplateParams, CONFIG_YML_TEMPLATE};
use crate::validation::validate_host_port;

#[test]
fn test_parse_template() {
    let cfg = parse_config_str(CONFIG_YML_TEMPLATE).unwrap();
    assert_eq!(cfg.prometheus_addr(), "127.0.0.1:9090");
    assert_eq!(cfg.http_addr(), "0.0.0.0:8090");
    assert_eq!(cfg.mysql.port, 3306);
    assert_eq!(cfg.etcd.servive_name, "prometheus");
}

#[test]
fn test_apply_defaults() {
    let mut cfg = parse_config_str("{}").unwrap();
    cfg.apply_defaults();
    assert_eq!(cfg.prometheus_addr(), "127.0.0.1:9090");
    assert_eq!(cfg.log_level(), "info");
    assert!(cfg.validate().is_ok());
