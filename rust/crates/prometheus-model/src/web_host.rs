//! 前端主机模型。
//!
//! 对应 `web/src/types/host.ts` 的 `interface Host`。

use serde::{Deserialize, Serialize};

/// 监控主机（原 `Host` 接口）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WebHost {
    #[serde(rename = "hostId", default)]
    pub host_id: i32,
    #[serde(rename = "targetIp", default)]
    pub target_ip: String,
    #[serde(rename = "deptName", default)]
    pub dept_name: String,
    #[serde(rename = "agentStatus", default)]
    pub agent_status: String,
    #[serde(rename = "operatingSystem", default)]
    pub operating_system: String,
    #[serde(rename = "monitorAgentStatus", default)]
    pub monitor_agent_status: String,
    #[serde(default)]
    pub version: String,
    #[serde(rename = "monitorVersion", default)]
    pub monitor_version: String,
    #[serde(default)]
    pub architecture: String,
    #[serde(rename = "registTime", default)]
    pub regist_time: String,
}

impl WebHost {
    /// 转换为规则表单中的告警机器项（`{hostId, ip}`）。
    pub fn to_rule_target(&self) -> crate::rule::RuleTarget {
        crate::rule::RuleTarget {
            id: 0,
            rule_id: 0,
            ip: self.target_ip.clone(),
            uuid: self.host_id.to_string(),
        }
    }
}
