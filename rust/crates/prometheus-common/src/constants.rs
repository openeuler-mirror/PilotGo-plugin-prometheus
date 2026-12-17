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

/// 指标：CPU 使用率。
pub const METRIC_CPU: &str = "cpu使用率";
/// 指标：内存使用率。
pub const METRIC_MEMORY: &str = "内存使用率";
/// 指标：网络流入。
pub const METRIC_NETWORK_RECEIVE: &str = "网络流入";
/// 指标：网络流出。
pub const METRIC_NETWORK_TRANSMIT: &str = "网络流出";
/// 指标：磁盘容量。
pub const METRIC_FILESYSTEM_STORAGE: &str = "磁盘容量";
/// 指标：服务器宕机。
pub const METRIC_DELAY: &str = "服务器宕机";
/// 指标：磁盘 IO。
pub const METRIC_DISK_IO: &str = "磁盘IO";
/// 指标：TCP 连接数。
pub const METRIC_TCP_NUM: &str = "TCP连接数";

/// 规则默认级别。
pub const DEFAULT_RULE_LEVELS: [&str; 4] = ["紧急", "严重", "中等严重", "警告"];
/// 告警状态候选值（`GetMonitorMetricsAndAlertLevel` 返回）。
pub const ALERT_STATES: [&str; 3] = ["活跃", "待处理", "已处理"];
/// 默认监控指标列表（`GetMonitorMetricsAndAlertLevel` 返回）。
pub const DEFAULT_METRICS: [&str; 7] = [
    "cpu使用率",
    "内存使用率",
    "网络流入",
    "网络流出",
    "磁盘容量",
    "服务器宕机",
    "TCP连接数",
];

/// 命令类型：安装 node_exporter。
pub const COMMAND_INSTALL_TYPE: &str = "install";
/// 命令类型：卸载 node_exporter。
pub const COMMAND_REMOVE_TYPE: &str = "uninstall";
/// 安装命令文本。
pub const COMMAND_INSTALL_CMD: &str = "yum install -y golang-github-prometheus-node_exporter && (echo '安装成功'; systemctl start node_exporter) || echo '安装失败'";
/// 卸载命令文本。
pub const COMMAND_REMOVE_CMD: &str = "yum remove -y golang-github-prometheus-node_exporter && echo '卸载成功' || echo '卸载失败'";
/// 命令成功输出关键字。
pub const RESULT_OK_MSG: [&str; 2] = ["安装成功", "卸载成功"];
/// node_exporter 默认端口。
pub const NODE_EXPORTER_PORT: &str = "9100";
/// 规则分组名称。
pub const RULE_GROUP_NAME: &str = "监控规则";
/// 测试规则分组名称。
pub const RULE_TEST_GROUP_NAME: &str = "test";
/// 数据库重复键错误信息。
pub const DUPLICATE_KEY_MSG: &str = "重复键违反唯一约束";
