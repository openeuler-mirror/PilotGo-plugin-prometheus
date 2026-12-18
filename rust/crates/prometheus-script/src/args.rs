//! 脚本参数解析。
//!
//! 对应 `init_prometheus_yml.sh` 的 `main $1 $2`：
//! - `$1`：插件 HTTP 地址（如 `127.0.0.1:8090`）
//! - `$2`：prometheus.yml 输出路径（如 `/etc/prometheus/prometheus.yml`）

use crate::paths::PROMETHEUS_CONFIG_PATH;

/// 脚本运行参数。
#[derive(Debug, Clone)]
pub struct ScriptArgs {
    pub http_addr: String,
    pub prometheus_yml_path: String,
}

impl Default for ScriptArgs {
    fn default() -> Self {
        Self {
            http_addr: "localhost:8090".to_string(),
            prometheus_yml_path: PROMETHEUS_CONFIG_PATH.to_string(),
        }
    }
}

/// 解析脚本参数列表（第 0 项视为脚本名）。
