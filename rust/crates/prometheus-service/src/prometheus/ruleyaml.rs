//! 规则 yaml 写入与 Prometheus 重载。
//!
//! 对应 `server/service/prometheus/ruleyaml.go`：
//! - `TestingUpdateRule`：写测试文件 → promtool 校验 → 删除
//! - `UpdateAlertYml`：备份 → 写文件并校验 → 失败回滚 → 重载 prometheus
//! - `updateAlertRuleYaml`：序列化 yaml 到文件

use std::sync::atomic::{AtomicBool, Ordering};

use prometheus_common::{AppError, Result};
use prometheus_model::AlertRuleYaml;
use prometheus_script::{PROMETHEUS_CONFIG_PATH, PROMETHEUS_RULES_BAK, PROMETHEUS_RULES_PATH, PROMETHEUS_YML_TEST};
use prometheus_utils::file::{file_save_string, remove_file};

use crate::prometheus::ruleyaml_tools::{
    backup_prom_alert_rule_yaml, reload_prometheus, roll_back_prom_alert_rule_yaml,
    validity_alert_rule_yaml,
};

/// 延迟 ticker 标记（原 `var SetDelayTicker bool`）。
pub static SET_DELAY_TICKER: AtomicBool = AtomicBool::new(false);

/// 生成测试文件并校验规则合规性（原 `TestingUpdateRule`）。
pub fn testing_update_rule(rule_yaml: &AlertRuleYaml) -> Result<()> {
    update_alert_rule_yaml(PROMETHEUS_YML_TEST, rule_yaml)?;
    remove_file(PROMETHEUS_YML_TEST)
        .map_err(|e| AppError::biz(format!("删除测试文件出错：{}", e)))?;
    Ok(())
}

/// 更新正式 rules.yaml 并重载 Prometheus（原 `UpdateAlertYml`）。
pub fn update_alert_yml(rule_yaml: &AlertRuleYaml) -> Result<()> {
    backup_prom_alert_rule_yaml()?;
    if let Err(e) = update_alert_rule_yaml(PROMETHEUS_RULES_PATH, rule_yaml) {
        tracing::error!("update alert rule yaml failed: {}", e);
        let _ = roll_back_prom_alert_rule_yaml();
        return Err(e);
    }
    if let Err(e) = reload_prometheus() {
        let _ = roll_back_prom_alert_rule_yaml();
        return Err(e);
    }
    Ok(())
}

/// 将规则结构序列化为 yaml 并写入指定文件，再做合规校验（原 `updateAlertRuleYaml`）。
pub fn update_alert_rule_yaml(rule_yaml_text: &str, rule_yaml: &AlertRuleYaml) -> Result<()> {
    let yaml = serde_yaml::to_string(rule_yaml)?;
    file_save_string(rule_yaml_text, &yaml)?;
    validity_alert_rule_yaml(rule_yaml_text)?;
    Ok(())
}

/// 记录需要 reload 的路径常量，供测试断言。
pub fn rule_yaml_paths() -> (&'static str, &'static str, &'static str) {
    (PROMETHEUS_RULES_PATH, PROMETHEUS_RULES_BAK, PROMETHEUS_CONFIG_PATH)
}

/// 读取并清除延迟标记（原 `SetDelayTicker = false`）。
pub fn consume_delay_ticker() -> bool {
    SET_DELAY_TICKER.swap(false, Ordering::SeqCst)
}
