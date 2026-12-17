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
