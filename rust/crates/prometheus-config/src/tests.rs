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
}

#[test]
fn test_validate_host_port() {
    assert!(validate_host_port("127.0.0.1:9090", "addr").is_ok());
    assert!(validate_host_port("127.0.0.1", "addr").is_err());
    assert!(validate_host_port(":9090", "addr").is_err());
}

#[test]
fn test_parse_invalid_yaml() {
    let bad = b"prometheus_server: [";
    assert!(parse_config_bytes(bad).is_err());
}

#[test]
fn test_render_template() {
    let mut params = ConfigTemplateParams::default();
    params.http_addr = "0.0.0.0:9000".to_string();
    let text = render_config_template(&params);
    assert!(text.contains("0.0.0.0:9000"));
}
