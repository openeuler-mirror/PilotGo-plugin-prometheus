//! 规则模板：监控指标 → PromQL 表达式 / 描述 / 摘要。
//!
//! 对应 `server/service/ruletemplate.go` 的 `AlertInfo`、指标常量与 `alertTemplate`。

use prometheus_common::{
    METRIC_CPU, METRIC_DELAY, METRIC_DISK_IO, METRIC_FILESYSTEM_STORAGE, METRIC_MEMORY,
    METRIC_NETWORK_RECEIVE, METRIC_NETWORK_TRANSMIT, METRIC_TCP_NUM,
};

/// 告警模板信息（原 `AlertInfo`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlertInfo {
    /// 告警规则表达式。
    pub expression: String,
    /// 告警描述。
    pub description: String,
    /// 告警摘要。
    pub summary: String,
}

/// 根据指标、阈值与分组标签生成 PromQL 模板（原 `alertTemplate`）。
