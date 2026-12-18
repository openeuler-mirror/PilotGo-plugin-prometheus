//! prometheus.yml 一致性检查与快照。
//!
//! 对应 `server/service/prometheus/backyml.go`：
//! - `checkPrometheusYmlConsistency`
//! - `resetPrometheusYml`
//! - `loadPrometheusYml`

use prometheus_common::Result;
use prometheus_script::{
    render_init_prometheus_yml_sh, PROMETHEUS_CONFIG_PATH, SAVED_YML_DATA,
};
use prometheus_utils::file::{file_read_string, file_save_string, is_file_exist};

use crate::prometheus::prometheusinit::init_yml;

/// 检查 prometheus.yml 是否与快照不一致（原 `checkPrometheusYmlConsistency`）。
///
/// 若快照文件不存在，则调用 [`reset_prometheus_yml`] 重置并返回 true。
pub fn check_prometheus_yml_consistency(http_listen_addr: &str) -> Result<bool> {
    if !is_file_exist(SAVED_YML_DATA) {
        reset_prometheus_yml(http_listen_addr)?;
        return Ok(true);
    }
    let saved_data = load_prometheus_yml()?;
    let current_content = file_read_string(PROMETHEUS_CONFIG_PATH)?;
    Ok(current_content != saved_data)
}

/// 重新初始化并保存快照（原 `resetPrometheusYml`）。
pub fn reset_prometheus_yml(http_listen_addr: &str) -> Result<()> {
    init_yml(http_listen_addr)?;
    let bs = file_read_string(PROMETHEUS_CONFIG_PATH)?;
    file_save_string(SAVED_YML_DATA, &bs)?;
    Ok(())
}

/// 读取上次保存的 prometheus.yml 快照（原 `loadPrometheusYml`）。
pub fn load_prometheus_yml() -> Result<String> {
    let resp_data = file_read_string(SAVED_YML_DATA)?;
    Ok(resp_data)
}

/// 计算期望的 prometheus.yml 内容（与脚本渲染保持一致）。
pub fn expected_prometheus_yml(http_listen_addr: &str) -> String {
    render_init_prometheus_yml_sh(http_listen_addr)
}
