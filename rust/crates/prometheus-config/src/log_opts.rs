//! 日志配置（对应 sdk `logger.LogOpts`）。
//!
//! Go 配置模板中 `log` 段落用于控制日志输出级别与落盘路径。

use serde::{Deserialize, Serialize};

/// 日志选项（原 `logger.LogOpts`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogOpts {
    /// 日志级别：debug / info / warn / error。
    #[serde(default = "default_level")]
    pub level: String,
    /// 日志目录。
    #[serde(default = "default_path")]
    pub path: String,
    /// 单个日志文件大小上限（MB）。
    #[serde(default = "default_max_size")]
    pub max_size: u32,
}

fn default_level() -> String {
    "info".to_string()
}

fn default_path() -> String {
    "./log".to_string()
}

fn default_max_size() -> u32 {
    100
}

impl Default for LogOpts {
    fn default() -> Self {
        Self {
            level: default_level(),
            path: default_path(),
            max_size: default_max_size(),
        }
    }
}

impl LogOpts {
    /// 返回可用于 tracing EnvFilter 的级别字符串。
    pub fn filter_level(&self) -> &str {
        if self.level.is_empty() {
            "info"
        } else {
            self.level.as_str()
        }
    }
}
