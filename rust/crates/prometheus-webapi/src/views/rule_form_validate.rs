//! 规则表单校验（对应 `web/src/views/ruleForm/customRule.ts` 与 `addRule.vue` 的 `rules`）。
//!
//! 自定义校验：
//! - `checkThreshold`：必须是 0-100 的整数（`Number.isInteger(parseInt(value))` 语义）
//! - `checkDuration`：必须是非负数字
//! 表单规则还包含各字段必填提示。

/// 校验常量（对应模板中 message 文案）。
pub const MSG_INPUT_NUMBER: &str = "请输入数字";
pub const MSG_THRESHOLD_RANGE: &str = "请输入0-100之间的数字";
pub const MSG_DURATION_NEGATIVE: &str = "请输入大于等于0的数字";

/// 校验阈值（原 `checkThreshold`）。
pub fn check_threshold(value: &str) -> Result<(), String> {
    let trimmed = value.trim();
    let parsed = match trimmed.parse::<f64>() {
        Ok(v) => v,
        Err(_) => return Err(MSG_INPUT_NUMBER.to_string()),
    };
    // parseInt 语义：提取整数部分后判断是否为整数数字。
    let int_part = trimmed
        .split('.')
        .next()
        .and_then(|s| s.parse::<i64>().ok());
    if int_part.is_none() {
        return Err(MSG_INPUT_NUMBER.to_string());
    }
    if parsed < 0.0 || parsed > 100.0 {
        return Err(MSG_THRESHOLD_RANGE.to_string());
    }
    Ok(())
}

/// 校验时长（原 `checkDuration`）。
pub fn check_duration(value: &str) -> Result<(), String> {
    let parsed = match value.trim().parse::<f64>() {
        Ok(v) => v,
        Err(_) => return Err(MSG_INPUT_NUMBER.to_string()),
    };
    if parsed.is_nan() {
        return Err(MSG_INPUT_NUMBER.to_string());
    }
    if parsed < 0.0 {
        return Err(MSG_DURATION_NEGATIVE.to_string());
    }
    Ok(())
}

/// 表单字段校验规则（对应 `ElForm` 的 `rules` 配置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldRule {
    pub field: &'static str,
    pub required: bool,
    pub message: &'static str,
    pub trigger: &'static str,
}

/// 返回全部表单规则（对应 `addRule.vue` 的 `rules` 对象）。
pub fn form_field_rules() -> Vec<FieldRule> {
    vec![
        FieldRule { field: "alertName", required: true, message: "请输入告警名称", trigger: "blur/change" },
        FieldRule { field: "threshold", required: true, message: "请输入告警阈值", trigger: "blur" },
        FieldRule { field: "duration", required: true, message: "请输入告警持续触发时间", trigger: "blur/change" },
        FieldRule { field: "ips", required: true, message: "请选择监控主机", trigger: "change" },
        FieldRule { field: "batches", required: true, message: "请选择主机批次", trigger: "change" },
        FieldRule { field: "metrics", required: true, message: "请选择监控指标", trigger: "change" },
        FieldRule { field: "severity", required: true, message: "请选择告警级别", trigger: "change" },
        FieldRule { field: "input_severity", required: true, message: "请输入告警级别", trigger: "blur/change" },
        FieldRule { field: "desc", required: true, message: "请输入自定义描述", trigger: "blur/change" },
    ]
}

/// 综合分析当前表单是否有效（等价 el-form validate）。
pub fn validate_form_fields(
    alert_name: &str,
    metrics: &str,
    severity: &str,
    input_severity: &str,
    show_level_input: bool,
    threshold: &str,
    duration: &str,
    desc: &str,
    ips: &[String],
) -> Result<(), String> {
    if alert_name.trim().is_empty() {
        return Err("请输入告警名称".to_string());
    }
    if ips.is_empty() {
        return Err("请选择监控主机".to_string());
    }
    if metrics.trim().is_empty() {
        return Err("请选择监控指标".to_string());
    }
    if show_level_input {
        if input_severity.trim().is_empty() {
            return Err("请输入告警级别".to_string());
        }
    } else if severity.trim().is_empty() {
        return Err("请选择告警级别".to_string());
    }
    check_threshold(threshold)?;
    check_duration(duration)?;
    if desc.trim().is_empty() {
        return Err("请输入自定义描述".to_string());
    }
    Ok(())
}
