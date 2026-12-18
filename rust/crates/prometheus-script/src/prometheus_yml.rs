//! `prometheus.yml` 模板。
//!
//! 对应 `server/scripts/prometheus.yml`，并将其中 http_sd_configs.url 的主机部分
//! 按传入的插件地址替换（原脚本中 `http://$1/plugin/prometheus/api/target`）。

/// 原始 `prometheus.yml` 模板（默认 localhost:8090）。
pub const PROMETHEUS_YML_TEMPLATE: &str = r#"# /etc/prometheus/prometheus.yml
global:
  scrape_interval: 15s
  evaluation_interval: 15s
rule_files:
  - /etc/prometheus/rules.yaml
scrape_configs:
  - job_name: node_exporter
    http_sd_configs:
      - url: http://localhost:8090/plugin/prometheus/api/target
        refresh_interval: 60s
"#;
