//! `rules.yaml` 初始内容与规则文件渲染。
//!
//! 对应 `server/scripts/rules.yaml`（`groups: - name: node rules:` 空规则组）。

use serde::{Deserialize, Serialize};

/// 原始 `rules.yaml` 内容。
pub const RULES_YAML_TEMPLATE: &str = "groups:\n- name: node\n  rules:\n";

/// 规则文件 group 的最小模型（用于解析/渲染）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RulesFileGroup {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub rules: Vec<serde_json::Value>,
}

/// 规则文件模型。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
