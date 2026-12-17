//! 命令行入口。
//!
//! 支持 `server`（默认）、`agent`、`init-script`（渲染脚本/配置模板）三个子命令。

use clap::{Parser, Subcommand};

/// 顶层 CLI。
#[derive(Debug, Parser)]
#[command(name = "prometheus-plugin", version, about = "PilotGo-plugin-prometheus (Rust rewrite)")]
pub struct Cli {
    /// 配置文件路径，默认 ./config.yml。
    #[arg(long, default_value = "./config.yml")]
    pub config: String,
    /// 子命令。
    #[command(subcommand)]
    pub command: Option<Commands>,
}
