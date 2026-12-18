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
pub struct RulesFile {
    #[serde(default)]
    pub groups: Vec<RulesFileGroup>,
}

/// 渲染空的 node 规则组（对应初始化脚本写入内容）。
pub fn render_rules_yaml() -> String {
    RULES_YAML_TEMPLATE.to_string()
}

/// 解析规则文件文本。
pub fn parse_rules_yaml(text: &str) -> Result<RulesFile, serde_yaml::Error> {
    serde_yaml::from_str(text)
}

/// 校验规则文本是否为合法的 groups 结构。
pub fn is_valid_rules_yaml(text: &str) -> bool {
    parse_rules_yaml(text).is_ok()
}
