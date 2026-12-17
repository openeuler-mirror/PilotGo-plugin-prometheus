//! PilotGo 插件 SDK 公共结构。
//!
//! 对应 Go 版 `git.../PilotGo/sdk/common`：
//! - `Tag`（机器列表标签，见 `server/plugin/client.go`）
//! - `CmdResult` / `Batch`（远程命令执行结果，见 `server/httphandler/runresult.go`）
//! - `Extention` / `MachineExtention` / `PageExtention`（菜单扩展，见 `server/service/extentions.go`）
//! - `Permission`（权限点，见 `server/service/permissions.go`）

use serde::{Deserialize, Serialize};

/// 标签类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagType {
    /// 正常标签（原 `common.TypeOk`）。
    Ok,
    /// 错误标签（原 `common.TypeError`）。
    Error,
}

/// 机器标签（原 `common.Tag`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
