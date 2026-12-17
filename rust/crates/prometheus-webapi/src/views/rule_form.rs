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

    /// 设置监控指标与级别选项（原 `getAllMetrics`）。
    pub fn set_metrics_options(&mut self, metrics: Vec<String>, levels: Vec<String>) {
        self.metrics = metrics;
        self.levels = levels;
    }

    /// 设置主机列表（原 `getAllHost`）。
    pub fn set_hosts(&mut self, hosts: Vec<WebHost>) {
        self.ips = hosts;
    }

    /// 保存前校验（原 `saveTaskData`）：校验通过时若自定义级别则覆盖 severity。
    pub fn prepare_submit(&mut self) -> Result<(), String> {
        if self.show_level_input {
            if let Some(level) = self.form.input_severity.clone() {
                self.form.severity = level;
            }
        }
        crate::views::rule_form_validate::validate_form_fields(
            &self.form.alert_name,
            &self.form.metrics,
            &self.form.severity,
            self.form.input_severity.as_deref().unwrap_or(""),
            self.show_level_input,
            &self.form.threshold_text(),
            &self.form.duration_text(),
            &self.form.desc,
            self.form.ips.as_deref().unwrap_or(&[]),
        )?;
        self.isLoading = true;
        Ok(())
    }

    /// 是否为更新提交（原 `props.isUpdate ? updateRule() : addRule()`）。
    pub fn submit_kind(&self) -> &'static str {
        if self.is_update {
            "update"
        } else {
            "add"
        }
    }
}
