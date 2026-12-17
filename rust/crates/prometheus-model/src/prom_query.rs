//! Prometheus 查询接口（`/api/v1/query`、`/api/v1/query_range`、`/api/v1/targets`）响应模型。
//!
//! 对应前端 `components/MyEcharts.vue` 中 `filterProm` 消费的数据结构，
//! 以及 `store/charts.ts` 中各面板的查询结果。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Prometheus 查询响应状态。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromResponse {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub data: Option<PromData>,
    #[serde(default)]
    pub error: Option<String>,
}

impl PromResponse {
    /// 是否成功且有结果。
    pub fn is_success(&self) -> bool {
        self.status == "success"
    }
}

/// 查询响应 data 段。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromData {
    #[serde(rename = "resultType", default)]
    pub result_type: String,
    #[serde(default)]
    pub result: Vec<PromResult>,
}

/// 单条结果。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromResult {
    #[serde(default)]
    pub metric: PromMetric,
    #[serde(default)]
    pub value: Value,
    #[serde(default)]
    pub values: Vec<Value>,
}

/// metric 标签集合（实例/分组/设备/挂载点等）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromMetric {
    #[serde(default)]
    pub instance: String,
    #[serde(default)]
    pub group: String,
    #[serde(rename = "job", default)]
    pub job: String,
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub fstype: String,
    #[serde(default)]
    pub mountpoint: String,
    #[serde(rename = "userName", default)]
    pub user_name: String,
    #[serde(rename = "departmentName", default)]
    pub department_name: String,
    #[serde(flatten)]
    pub extra: Value,
}

/// `/api/v1/targets` 的活跃目标。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActiveTarget {
    #[serde(default)]
    pub labels: TargetLabels,
    #[serde(default)]
    pub scrape_pool: String,
    #[serde(default)]
    pub health: String,
}

/// 目标 labels。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TargetLabels {
    #[serde(default)]
    pub instance: String,
    #[serde(rename = "job", default)]
    pub job: String,
}

/// `/api/v1/targets` 响应 data。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TargetsData {
    #[serde(rename = "activeTargets", default)]
    pub active_targets: Vec<ActiveTarget>,
}

/// `/api/v1/targets` 顶层响应。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TargetsResponse {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub data: TargetsData,
}
