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

impl RenderConfig {
    /// 使用默认路径构造。
    pub fn new(http_addr: &str) -> Self {
        Self {
            http_addr: http_addr.to_string(),
            prometheus_yml_path: PROMETHEUS_CONFIG_PATH.to_string(),
        }
    }
}

/// 渲染结果集合。
#[derive(Debug, Clone)]
pub struct RenderedConfigs {
    pub init_script: String,
    pub prometheus_yml: String,
    pub rules_yaml: String,
}

/// 渲染三份文件。
pub fn render_configs(cfg: &RenderConfig) -> RenderedConfigs {
    let rendered_yml = render_prometheus_yml(&cfg.http_addr);
    let script_yml = render_init_prometheus_yml_sh(&cfg.http_addr);
    debug_assert_eq!(rendered_yml.lines().count(), script_yml.lines().count());
    RenderedConfigs {
        init_script: render_init_script(&cfg.http_addr, &cfg.prometheus_yml_path),
        prometheus_yml: rendered_yml,
        rules_yaml: render_rules_yaml(),
    }
}

/// 返回规则文件初始内容（带路径注释）。
pub fn render_rules_file_with_comment() -> String {
    format!("# {}\n{}", PROMETHEUS_RULES_PATH, initial_rules_yaml())
}
