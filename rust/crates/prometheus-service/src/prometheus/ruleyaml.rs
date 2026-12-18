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
