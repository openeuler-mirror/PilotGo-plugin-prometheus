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
    }

    /// 编辑模式初始化（原 `onMounted` 中 `if (rowItem && props.isUpdate)`）。
    pub fn init_for_update(&mut self, row: &WebConfigRule) {
        self.is_update = true;
        self.form.id = row.id;
        self.form.ips = Some(
            row.alert_targets
                .iter()
                .filter_map(|t| t.get("ip").and_then(|ip| ip.as_str()).map(|s| s.to_string()))
                .collect(),
        );
        self.form.alert_targets = row.alert_targets.clone();
        self.form.alert_name = row.alert_name.clone();
        self.form.alert_label = row.alert_label.clone();
        self.form.desc = row.desc.clone();
        self.form.metrics = row.metrics.clone();
        self.form.duration = row.duration.clone();
        self.form.severity = row.severity.clone();
        self.form.threshold = row.threshold.clone();
    }

