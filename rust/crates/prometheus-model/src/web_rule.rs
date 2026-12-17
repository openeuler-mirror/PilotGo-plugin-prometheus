//! 前端规则表单模型。
//!
//! 对应 `web/src/types/rule.ts` 的 `interface ConfigRule`。

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 规则表单（原 `ConfigRule` 接口，带 `[key: string]: unknown` 扩展字段）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebConfigRule {
    #[serde(default)]
    pub id: Option<i32>,
    #[serde(default)]
    pub metrics: String,
    #[serde(default)]
    pub ips: Option<Vec<String>>,
    #[serde(default)]
    pub batches: Vec<Value>,
    #[serde(default)]
    pub batches_str: String,
