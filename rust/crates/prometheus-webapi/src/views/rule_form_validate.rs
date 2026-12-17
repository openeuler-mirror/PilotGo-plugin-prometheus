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
