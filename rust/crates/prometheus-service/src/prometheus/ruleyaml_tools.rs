//! 规则文件校验/备份/回滚/重载工具。
//!
//! 对应 `server/service/prometheus/ruleyaml.go` 中 `validityAlertRuleYaml`、
//! `backupPromAlertRuleYaml`、`rollBackPromAlertRuleYaml`、`reloadPrometheus`。

use prometheus_common::{AppError, Result};
use prometheus_script::{
    PROMETHEUS_RULES_BAK, PROMETHEUS_RULES_PATH, PROMTOOL_CHECK_CONFIG,
    SYSTEMCTL_RESTART_PROMETHEUS,
};
use prometheus_utils::command::run_command;

use crate::prometheus::ruleyaml::SET_DELAY_TICKER;

/// 校验 prometheus 配置与规则文件（原 `validityAlertRuleYaml`）。
pub fn validity_alert_rule_yaml(rule_yaml_text: &str) -> Result<()> {
    let out = run_command(PROMTOOL_CHECK_CONFIG)?;
    if !out.stderr.is_empty() {
        return Err(AppError::biz(format!(
            "prometheus配置文件有误:{}",
            out.stderr
        )));
    }
    let cmd_rule = format!("promtool check rules {}", rule_yaml_text);
    let out_rule = run_command(&cmd_rule)?;
    if !out_rule.stderr.is_empty() {
        return Err(AppError::biz(format!(
            "告警规则配置文件有误:{}",
            out_rule.stderr
        )));
    }
    Ok(())
}

/// 备份规则文件（原 `backupPromAlertRuleYaml`）。
pub fn backup_prom_alert_rule_yaml() -> Result<()> {
    let cmd_line = format!("cp {} {}", PROMETHEUS_RULES_PATH, PROMETHEUS_RULES_BAK);
    let out = run_command(&cmd_line)?;
    if !out.stderr.is_empty() {
        return Err(AppError::biz(format!("备份告警规则文件有误:{}", out.stderr)));
    }
    Ok(())
}

/// 回滚规则文件（原 `rollBackPromAlertRuleYaml`）。
pub fn roll_back_prom_alert_rule_yaml() -> Result<()> {
    let cmd_line = format!("cp {} {}", PROMETHEUS_RULES_BAK, PROMETHEUS_RULES_PATH);
    let out = run_command(&cmd_line)?;
    if !out.stderr.is_empty() {
        return Err(AppError::biz(format!("恢复规则配置文件有误:{}", out.stderr)));
    }
    Ok(())
}

/// 重启 prometheus 并打上延迟标记（原 `reloadPrometheus`）。
pub fn reload_prometheus() -> Result<()> {
    let out = run_command(SYSTEMCTL_RESTART_PROMETHEUS)?;
    if !out.stderr.is_empty() {
        return Err(AppError::biz(format!("重启prometheus失败:{}", out.stderr)));
    }
    SET_DELAY_TICKER.store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

/// 构造 promtool 规则检查命令。
pub fn promtool_check_rules_cmd(rule_yaml_text: &str) -> String {
    format!("promtool check rules {}", rule_yaml_text)
}
