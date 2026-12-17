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
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "type")]
    pub tag_type: TagType,
    #[serde(rename = "data")]
    pub data: String,
}

impl Tag {
    /// 构造监控标签（type=Ok, data=监控）。
    pub fn monitoring(uuid: &str) -> Self {
        Self {
            uuid: uuid.to_string(),
            tag_type: TagType::Ok,
            data: "监控".to_string(),
        }
    }

    /// 构造未监控标签（type=Error, data=""）。
    pub fn not_monitoring(uuid: &str) -> Self {
        Self {
            uuid: uuid.to_string(),
            tag_type: TagType::Error,
            data: String::new(),
        }
    }
}

/// 远程命令执行结果（原 `common.CmdResult`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CmdResult {
    #[serde(rename = "machineUUID", default)]
    pub machine_uuid: String,
    #[serde(rename = "machineIP", default)]
    pub machine_ip: String,
    #[serde(rename = "stdout", default)]
    pub stdout: String,
    #[serde(rename = "stderr", default)]
    pub stderr: String,
    #[serde(rename = "exitCode", default)]
    pub exit_code: i32,
}

/// 批量执行参数（原 `common.Batch`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Batch {
    #[serde(rename = "machineUUIDs", default)]
    pub machine_uuids: Vec<String>,
}

/// 扩展类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtentionKind {
    /// 机器扩展（原 `common.ExtentionMachine`）。
    Machine,
    /// 页面扩展（原 `common.ExtentionPage`）。
    Page,
}

/// 扩展定义（原 `common.Extention`，机器/页面扩展的公共描述）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extention {
    #[serde(rename = "type")]
    pub kind: ExtentionKind,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "permission")]
    pub permission: String,
}

/// 机器扩展（原 `common.MachineExtention`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineExtention {
    #[serde(rename = "type")]
    pub kind: ExtentionKind,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "permission")]
    pub permission: String,
}

impl MachineExtention {
    /// 转换为通用扩展。
    pub fn into_extention(self) -> Extention {
        Extention {
            kind: self.kind,
            name: self.name,
            url: self.url,
            permission: self.permission,
        }
    }
}

/// 页面扩展（原 `common.PageExtention`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageExtention {
    #[serde(rename = "type")]
    pub kind: ExtentionKind,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "permission")]
    pub permission: String,
}

impl PageExtention {
    /// 转换为通用扩展。
    pub fn into_extention(self) -> Extention {
        Extention {
            kind: self.kind,
            name: self.name,
            url: self.url,
            permission: self.permission,
        }
    }
}

/// 权限点（原 `common.Permission`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    #[serde(rename = "resource")]
    pub resource: String,
    #[serde(rename = "operate")]
    pub operate: String,
}
