//! 规则表单页面逻辑（对应 `web/src/views/ruleForm/addRule.vue` 的 script 部分）。
//!
//! 状态：`form`（ConfigRule 默认值）、`ips` 主机列表、`metrics`/`levels` 选项、
//! `unit` 阈值单位、`select_level_type`/`showLevelInput`、`isLoading`。

use prometheus_model::web_host::WebHost;
use prometheus_model::web_rule::WebConfigRule;

/// 表单页面状态。
#[derive(Debug, Clone)]
pub struct RuleFormView {
    pub form: WebConfigRule,
    pub is_update: bool,
    pub ips: Vec<WebHost>,
    pub metrics: Vec<String>,
    pub levels: Vec<String>,
    pub unit: String,
    pub select_level_type: String,
    pub show_level_input: bool,
    pub isLoading: bool,
    pub rule: Option<prometheus_model::rule::Rule>,
}

impl Default for RuleFormView {
    fn default() -> Self {
        Self {
            form: WebConfigRule::form_default(),
            is_update: false,
            ips: Vec::new(),
            metrics: Vec::new(),
            levels: Vec::new(),
            unit: "%".to_string(),
            select_level_type: "select".to_string(),
            show_level_input: false,
            isLoading: false,
            rule: None,
        }
    }
}

impl RuleFormView {
    /// 创建表单页。
    pub fn new() -> Self {
        Self::default()
