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
pub fn alert_template(metric_list: &str, threshold: &str, label_key: &str) -> AlertInfo {
    match metric_list {
        METRIC_CPU => AlertInfo {
            expression: format!(
                "100 - (avg by (instance,group)(irate(node_cpu_seconds_total{{mode='idle',group='{}'}}[5m])) * 100) > {}",
                label_key, threshold
            ),
            description: format!("CPU使用大于{}%，当前使用率{{{{ $value }}}}%. ", threshold),
            summary: "CPU使用率过高,请尽快处理!".to_string(),
        },
        METRIC_MEMORY => AlertInfo {
            expression: format!(
                "(node_memory_MemFree_bytes{{group='{}''}}+node_memory_Cached_bytes{{group='{}'}}+node_memory_Buffers_bytes{{group='{}'}}) / node_memory_MemTotal_bytes{{group='{}'}} * 100 > {}",
                label_key, label_key, label_key, label_key, threshold
            ),
            summary: "内存使用率过高，请尽快处理!".to_string(),
            description: format!("内存使用率超过{}%,当前使用率{{{{ $value }}}}%.", threshold),
        },
        METRIC_NETWORK_RECEIVE => AlertInfo {
            expression: format!(
                "((sum(rate (node_network_receive_bytes_total{{device!~'tap.*|veth.*|br.*|docker.*|virbr*|lo*',group='{}'}}[5m])) by (instance,group,userName,departmentName)) / 100) > {}",
                label_key, threshold
            ),
            summary: "流入网络带宽过高，请尽快处理!".to_string(),
            description: format!("流入网络带宽持续高于{}KB. RX带宽使用量{{{{$value}}}} KB.", threshold),
        },
        METRIC_NETWORK_TRANSMIT => AlertInfo {
            expression: format!(
                "((sum(rate (node_network_transmit_bytes_total{{device!~'tap.*|veth.*|br.*|docker.*|virbr*|lo*',group='{}'}}[5m])) by (instance,group,userName,departmentName)) / 100) > {}",
                label_key, threshold
            ),
            summary: "流出网络带宽过高，请尽快处理!".to_string(),
            description: format!("流出网络带宽持续高于{}KB. RX带宽使用量{{{{$value}}}} KB.", threshold),
        },
        METRIC_FILESYSTEM_STORAGE => AlertInfo {
            expression: format!(
                "100-(node_filesystem_avail_bytes{{mountpoint='/',group='{}'}}/node_filesystem_size_bytes{{mountpoint='/',group='{}'}})*100 > {}",
                label_key, label_key, threshold
            ),
            summary: "磁盘分区使用率过高，请尽快处理".to_string(),
            description: format!("磁盘分区使用大于{}%，当前使用率{{{{ $value }}}}%.", threshold),
        },
        METRIC_DELAY => AlertInfo {
            expression: format!("up{{group='{}'}} == 0", label_key),
            summary: "服务器宕机，请尽快处理!".to_string(),
            description: "服务器宕机时间过长，当前状态{{ $value }}.".to_string(),
        },
        METRIC_DISK_IO => AlertInfo {
            expression: format!(
                "avg(irate(node_disk_io_time_seconds_total{{group='{}'}}[1m])) by(instance,job,group,userName,departmentName)* 100 > {}",
                label_key, threshold
            ),
            summary: "流入磁盘IO使用率过高,请尽快处理!".to_string(),
            description: format!("流入磁盘IO大于{}%,当前使用率{{{{ $value }}}}%.", threshold),
        },
        METRIC_TCP_NUM => AlertInfo {
            expression: format!("node_netstat_Tcp_CurrEstab {{group='{}'}}> {}", label_key, threshold),
            summary: "TCP连接数过高!".to_string(),
            description: format!("TCP连接数大于{},当前连接数为{{{{ $value }}}}.", threshold),
        },
        _ => AlertInfo::default(),
    }
}
