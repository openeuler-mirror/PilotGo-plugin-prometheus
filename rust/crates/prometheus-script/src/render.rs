//! 一次性渲染全部脚本/配置文件。
//!
//! 组合 `init_prometheus_yml.sh`、`prometheus.yml`、`rules.yaml` 三者的生成结果，
//! 供 `prometheusinit::init` 与运维工具复用。

use crate::init_script::{initial_rules_yaml, render_init_prometheus_yml_sh, render_init_script};
use crate::paths::{PROMETHEUS_CONFIG_PATH, PROMETHEUS_RULES_PATH};
use crate::prometheus_yml::render_prometheus_yml;
use crate::rules_yaml::render_rules_yaml;

/// 渲染参数。
#[derive(Debug, Clone)]
pub struct RenderConfig {
    /// 插件 HTTP 监听地址（写入服务发现 URL）。
    pub http_addr: String,
    /// prometheus.yml 目标路径。
    pub prometheus_yml_path: String,
}
