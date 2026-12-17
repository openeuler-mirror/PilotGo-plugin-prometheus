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
