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
pub fn parse_script_args(args: &[String]) -> Result<ScriptArgs, String> {
    let positional: Vec<&String> = args.iter().skip(1).collect();
    if positional.is_empty() {
        return Err("missing args: usage init_prometheus_yml.sh <http_addr> <prometheus_yml_path>".to_string());
    }
    let http_addr = positional[0].clone();
    let prometheus_yml_path = if positional.len() > 1 {
        positional[1].clone()
    } else {
        PROMETHEUS_CONFIG_PATH.to_string()
    };
    if http_addr.is_empty() {
        return Err("http_addr is empty".to_string());
    }
    Ok(ScriptArgs {
        http_addr,
        prometheus_yml_path,
    })
}

/// 生成 shell 调用命令行。
pub fn build_script_command(script_path: &str, args: &ScriptArgs) -> String {
    format!("sh {} {} {}", script_path, args.http_addr, args.prometheus_yml_path)
}
