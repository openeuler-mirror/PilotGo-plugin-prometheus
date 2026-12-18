//! `init_prometheus_yml.sh` 脚本内容与渲染。
//!
//! 原脚本接收两个参数：`$1` 为插件 HTTP 地址（写入 http_sd_configs.url），
//! `$2` 为 prometheus.yml 输出路径；同时重置 rules.yaml 并重启 prometheus。

use crate::paths::PROMETHEUS_RULES_PATH;
use crate::prometheus_yml::render_prometheus_yml;

/// 原始 `init_prometheus_yml.sh` 内容。
pub const INIT_PROMETHEUS_YML_SH: &str = r#"inityml(){
# init prometheus yml  
cat>$2<<EOF
global:
  scrape_interval: 15s
  evaluation_interval: 15s
rule_files:
  - /etc/prometheus/rules.yaml
scrape_configs:
  - job_name: node_exporter
    http_sd_configs:
    - url: http://$1/plugin/prometheus/api/target
      refresh_interval: 60s
EOF
cat>/etc/prometheus/rules.yaml<<EOF
groups:
- name: node
  rules:
EOF
echo "初始化"
# restart
systemctl restart prometheus;

}

main(){
	inityml $1 $2
}
main $1 $2
"#;

/// 空规则文件内容（脚本中写入 `/etc/prometheus/rules.yaml`）。
pub const EMPTY_RULES_YAML: &str = "groups:\n- name: node\n  rules:\n";

/// 渲染初始化脚本（保持 shell 结构，仅注入参数说明注释）。
pub fn render_init_script(http_addr: &str, prometheus_yml_path: &str) -> String {
    format!(
        "#!/bin/bash\n# rendered by prometheus-script: http_addr={} prometheus_yml={}\n{}",
        http_addr, prometheus_yml_path, INIT_PROMETHEUS_YML_SH
    )
}

/// 直接生成要写入 `/etc/prometheus/prometheus.yml` 的内容（脚本等价逻辑）。
pub fn render_init_prometheus_yml_sh(http_addr: &str) -> String {
    render_prometheus_yml(http_addr)
}

/// 生成初始化后 rules.yaml 的初始内容。
pub fn initial_rules_yaml() -> String {
    format!("# {}\n{}", PROMETHEUS_RULES_PATH, EMPTY_RULES_YAML)
}
