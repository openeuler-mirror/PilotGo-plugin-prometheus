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

/// 子命令。
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 启动插件 HTTP 服务（默认）。
    Server,
    /// 启动 eBPF 网络探针。
    Agent,
    /// 渲染 prometheus 初始化脚本/配置模板。
    InitScript {
        /// 插件 HTTP 地址。
        #[arg(long, default_value = "127.0.0.1:8090")]
        http_addr: String,
    },
}

impl Cli {
