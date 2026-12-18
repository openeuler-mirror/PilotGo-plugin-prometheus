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
