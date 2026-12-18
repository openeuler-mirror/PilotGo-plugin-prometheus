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
