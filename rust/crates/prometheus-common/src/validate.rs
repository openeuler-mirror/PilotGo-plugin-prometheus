//! 通用校验工具。
//!
//! 对应前端 `views/ruleForm/customRule.ts` 的阈值/时长校验与后端处理状态常量校验，
//! 以纯函数形式统一提供。

/// 校验告警阈值是否在 0-100 之间（原 `checkThreshold`）。
pub fn check_threshold(value: &str) -> std::result::Result<(), String> {
    let parsed = match value.trim().parse::<f64>() {
        Ok(v) => v,
        Err(_) => return Err("请输入数字".to_string()),
    };
    if parsed.fract() != 0.0 {
        return Err("请输入数字".to_string());
    }
    if !(0.0..=100.0).contains(&parsed) {
        return Err("请输入0-100之间的数字".to_string());
    }
    Ok(())
}

/// 校验持续触发时长是否为非负数字（原 `checkDuration`）。
pub fn check_duration(value: &str) -> std::result::Result<(), String> {
    let parsed = match value.trim().parse::<f64>() {
        Ok(v) => v,
        Err(_) => return Err("请输入数字".to_string()),
    };
    if parsed < 0.0 {
        return Err("请输入大于等于0的数字".to_string());
    }
    Ok(())
}

/// 校验处理状态是否为合法取值。
pub fn check_handle_state(state: &str) -> bool {
    matches!(state, "待确认" | "已确认" | "已完成")
}

/// 校验告警状态是否为合法取值。
pub fn check_alert_state(state: &str) -> bool {
    matches!(state, "活跃" | "待处理" | "已处理")
}

/// 校验命令类型是否为 install/uninstall。
pub fn check_command_kind(kind: &str) -> bool {
    kind == "install" || kind == "uninstall"
}
