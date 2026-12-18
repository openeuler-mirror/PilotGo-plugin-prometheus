//! Prometheus 初始化流程。
//!
//! 对应 `server/service/prometheus/prometheusinit.go` 的 `Init` / `initPrometheusYml` /
//! `backup` / `initYml`。

use prometheus_common::{AppError, Result};
use prometheus_script::{PROMETHEUS_CONFIG_PATH, PROMETHEUS_YML_BAK, PROMETHEUS_YML_INIT_SCRIPT, PROMETHEUS_VERSION_CMD};
use prometheus_utils::command::run_command;

use crate::prometheus::backyml::check_prometheus_yml_consistency;

/// 启动时检查 prometheus 版本与配置（原 `prometheus.Init`）。
pub fn init(http_listen_addr: &str) -> Result<()> {
    let version = detect_prometheus_minor_version();
    if version <= 28 {
        return Err(AppError::biz("please install prometheus greater than 2.28"));
    }
