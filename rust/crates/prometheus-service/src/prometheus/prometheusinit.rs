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
    let ok = check_prometheus_yml_consistency(http_listen_addr)?;
    if ok {
        init_prometheus_yml(http_listen_addr)?;
    }
    Ok(())
}

/// 执行版本探测命令并解析次版本号（原 `Init` 中的 grep/awk）。
pub fn detect_prometheus_minor_version() -> i32 {
    match run_command(PROMETHEUS_VERSION_CMD) {
        Ok(out) => out.stdout.trim().parse::<i32>().unwrap_or(0),
        Err(e) => {
            tracing::error!("check prometheus version failed: {}", e);
            0
        }
    }
}

/// 备份并初始化 prometheus.yml（原 `initPrometheusYml`）。
pub fn init_prometheus_yml(http_listen_addr: &str) -> Result<()> {
    backup()?;
    init_yml(http_listen_addr)?;
    tracing::debug!("prometheus init success");
    Ok(())
}

/// 备份现有 prometheus.yml（原 `backup`）。
pub fn backup() -> Result<()> {
    let cmd_line = format!("cp {} {}", PROMETHEUS_CONFIG_PATH, PROMETHEUS_YML_BAK);
    let out = run_command(&cmd_line)?;
    if out.is_clean_success() {
        return Ok(());
    }
    Err(AppError::biz(format!("backup prometheus yml failed: {}", out.stderr)))
}

/// 执行初始化脚本（原 `initYml`）。
pub fn init_yml(httaddr: &str) -> Result<()> {
    let cmd_line = format!(
        "sh {} {} {}",
        PROMETHEUS_YML_INIT_SCRIPT, httaddr, PROMETHEUS_CONFIG_PATH
    );
    let out = run_command(&cmd_line)?;
    if out.is_clean_success() {
        return Ok(());
    }
    Err(AppError::biz(out.stderr))
}
