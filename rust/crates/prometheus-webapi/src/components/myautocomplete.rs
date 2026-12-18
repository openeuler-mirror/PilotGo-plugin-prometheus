//! 自动补全搜索框逻辑（对应 `web/src/components/MyAutoComplete.vue`）。
//!
//! 行为：`querySearch` 基于输入过滤 `all_data`（前缀匹配 value）；
//! `handleChange` 在选中项为空时触发 blur；支持 change / input 两个事件。

use serde::{Deserialize, Serialize};

/// 搜索项（原 `interface SearchItem { value: string; [key: string]: string }`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SearchItem {
    pub value: String,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, String>,
}

impl SearchItem {
    /// 构造搜索项。
    pub fn new(value: &str) -> Self {
        Self {
            value: value.to_string(),
