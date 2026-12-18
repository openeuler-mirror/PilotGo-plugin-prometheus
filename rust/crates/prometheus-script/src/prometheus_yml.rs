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

/// 默认采集间隔。
pub const SCRAPE_INTERVAL: &str = "15s";
/// 默认评估间隔。
pub const EVALUATION_INTERVAL: &str = "15s";
/// 服务发现刷新间隔。
pub const REFRESH_INTERVAL: &str = "60s";
/// job 名称。
pub const JOB_NAME: &str = "node_exporter";
/// HTTP 服务发现路径。
pub const SD_TARGET_PATH: &str = "/plugin/prometheus/api/target";

/// 按插件地址渲染 prometheus.yml 内容（脚本 `cat>$2<<EOF` 等价）。
pub fn render_prometheus_yml(http_addr: &str) -> String {
    format!(
        "global:\n  scrape_interval: {scrape}\n  evaluation_interval: {eval}\nrule_files:\n  - /etc/prometheus/rules.yaml\nscrape_configs:\n  - job_name: {job}\n    http_sd_configs:\n    - url: http://{addr}{path}\n      refresh_interval: {refresh}\n",
        scrape = SCRAPE_INTERVAL,
        eval = EVALUATION_INTERVAL,
        job = JOB_NAME,
        addr = http_addr,
        path = SD_TARGET_PATH,
        refresh = REFRESH_INTERVAL,
    )
}

/// 解析模板中的服务发现 URL（便于一致性检查）。
pub fn extract_sd_url(yaml_text: &str) -> Option<String> {
    for line in yaml_text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("- url:") {
            return Some(trimmed.trim_start_matches("- url:").trim().to_string());
        }
    }
    None
}
