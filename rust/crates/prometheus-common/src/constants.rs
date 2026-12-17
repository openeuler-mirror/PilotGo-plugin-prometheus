//! 全局常量：告警状态、处理状态、监控指标、命令类型与命令文本。
//!
//! 对应 `server/service/alertservice.go`（Firing/WaitProcess/Completed）、
//! `server/service/ruletemplate.go`（指标名）、`server/service/runresult.go`（命令常量）。

/// 告警状态：活跃（原 `Firing`）。
pub const FIRING: &str = "活跃";
/// 告警状态：待处理（原 `WaitProcess`）。
pub const WAIT_PROCESS: &str = "待处理";
/// 告警状态：已处理（原 `Completed`）。
pub const COMPLETED: &str = "已处理";

/// 处理状态：待确认。
pub const HANDLE_WAIT_CONFIRM: &str = "待确认";
/// 处理状态：已确认。
pub const HANDLE_CONFIRMED: &str = "已确认";
/// 处理状态：已完成。
pub const HANDLE_COMPLETED: &str = "已完成";
