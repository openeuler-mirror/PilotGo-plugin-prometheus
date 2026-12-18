//! 插件扩展菜单定义。
//!
//! 对应 `server/service/extentions.go` 的 `GetExtentions`：
//! 机器扩展（安装/卸载 exporter）与页面扩展（监控大屏/告警配置/告警列表）。

use prometheus_common::{Extention, ExtentionKind, MachineExtention, PageExtention};
use prometheus_common::{COMMAND_INSTALL_TYPE, COMMAND_REMOVE_TYPE};

/// 安装 exporter 扩展（原 `me1`）。
pub fn machine_extention_install() -> MachineExtention {
    MachineExtention {
        kind: ExtentionKind::Machine,
        name: "安装exporter".to_string(),
        url: format!("/plugin/prometheus/api/run?type={}", COMMAND_INSTALL_TYPE),
        permission: "plugin.prometheus.agent/install".to_string(),
    }
}

/// 卸载 exporter 扩展（原 `me2`）。
pub fn machine_extention_remove() -> MachineExtention {
    MachineExtention {
        kind: ExtentionKind::Machine,
        name: "卸载exporter".to_string(),
        url: format!("/plugin/prometheus/api/run?type={}", COMMAND_REMOVE_TYPE),
        permission: "plugin.prometheus.agent/uninstall".to_string(),
    }
}

/// 页面扩展列表（原 `pe1`~`pe3`）。
pub fn page_extentions() -> Vec<PageExtention> {
    vec![
        PageExtention {
            kind: ExtentionKind::Page,
            name: "监控大屏".to_string(),
            url: "/".to_string(),
            permission: "plugin.prometheus.page/menu".to_string(),
        },
        PageExtention {
            kind: ExtentionKind::Page,
            name: "告警配置".to_string(),
            url: "/rule".to_string(),
            permission: "plugin.prometheus.page/menu".to_string(),
        },
        PageExtention {
            kind: ExtentionKind::Page,
            name: "告警列表".to_string(),
            url: "/alert".to_string(),
            permission: "plugin.prometheus.page/menu".to_string(),
        },
    ]
}

/// 获取全部扩展（原 `service.GetExtentions`）。
pub fn get_extentions() -> Vec<Extention> {
    let mut ex_val: Vec<Extention> = Vec::new();
    ex_val.push(machine_extention_install().into_extention());
    ex_val.push(machine_extention_remove().into_extention());
    for p in page_extentions() {
        ex_val.push(p.into_extention());
    }
    ex_val
}
