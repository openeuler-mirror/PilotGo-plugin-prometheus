//! prometheus-script 单元测试。

use crate::args::{build_script_command, parse_script_args, ScriptArgs};
use crate::init_script::INIT_PROMETHEUS_YML_SH;
use crate::prometheus_yml::{extract_sd_url, render_prometheus_yml, PROMETHEUS_YML_TEMPLATE};
use crate::render::{render_configs, RenderConfig};
use crate::rules_yaml::{is_valid_rules_yaml, render_rules_yaml, RULES_YAML_TEMPLATE};

#[test]
fn test_render_prometheus_yml() {
    let text = render_prometheus_yml("10.0.0.1:8090");
    assert!(text.contains("url: http://10.0.0.1:8090/plugin/prometheus/api/target"));
    assert_eq!(
        extract_sd_url(&text).unwrap(),
        "http://10.0.0.1:8090/plugin/prometheus/api/target"
    );
    assert!(extract_sd_url(PROMETHEUS_YML_TEMPLATE).unwrap().contains("localhost:8090"));
}

#[test]
fn test_init_script_constants() {
    assert!(INIT_PROMETHEUS_YML_SH.contains("inityml $1 $2"));
    assert!(INIT_PROMETHEUS_YML_SH.contains("systemctl restart prometheus"));
}

#[test]
fn test_rules_yaml() {
    assert_eq!(render_rules_yaml(), RULES_YAML_TEMPLATE);
    assert!(is_valid_rules_yaml(RULES_YAML_TEMPLATE));
    assert!(!is_valid_rules_yaml("groups: ["));
}

#[test]
fn test_render_configs() {
    let cfg = RenderConfig::new("127.0.0.1:8090");
    let rendered = render_configs(&cfg);
    assert!(rendered.prometheus_yml.contains("127.0.0.1:8090"));
    assert!(rendered.init_script.contains("#!/bin/bash"));
    assert!(rendered.rules_yaml.contains("name: node"));
}

#[test]
fn test_parse_args() {
    let args = vec![
        "init_prometheus_yml.sh".to_string(),
        "127.0.0.1:8090".to_string(),
        "/tmp/prometheus.yml".to_string(),
    ];
    let parsed = parse_script_args(&args).unwrap();
    assert_eq!(parsed.http_addr, "127.0.0.1:8090");
    assert_eq!(parsed.prometheus_yml_path, "/tmp/prometheus.yml");
    assert!(parse_script_args(&["only-name".to_string()]).is_err());
    let cmd = build_script_command("scripts/init.sh", &ScriptArgs::default());
    assert!(cmd.starts_with("sh scripts/init.sh"));
}
