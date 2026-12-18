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
            extra: std::collections::HashMap::new(),
        }
    }
}

/// 自动补全组件状态。
#[derive(Debug, Clone, Default)]
pub struct AutoComplete {
    pub search_key: String,
    pub all_data: Vec<SearchItem>,
    pub placeholder: String,
    pub blurred: bool,
}

impl AutoComplete {
    /// 创建组件（默认 placeholder "请输入关键字"）。
    pub fn new(placeholder: &str) -> Self {
        Self {
            search_key: String::new(),
            all_data: Vec::new(),
            placeholder: placeholder.to_string(),
            blurred: false,
        }
    }

    /// 更新数据源（原 `watch(() => props.all_data)`）。
    pub fn set_all_data(&mut self, data: Vec<SearchItem>) {
        self.all_data = data;
    }

    /// 前缀过滤（原 `createFilter` + `querySearch`）。
    pub fn query_search(&self, query_string: &str) -> Vec<SearchItem> {
        if query_string.is_empty() {
            return self.all_data.clone();
        }
        self.all_data
            .iter()
            .filter(|item| item.value.starts_with(query_string))
            .cloned()
            .collect()
    }

    /// 搜索事件（原 `handleChange`），返回 `(选中项, 输入关键字)`。
    pub fn handle_change(&mut self, value: Option<SearchItem>) -> (Option<SearchItem>, String) {
        if value.is_none() {
            self.blur();
        }
        (value, self.search_key.clone())
    }

    /// 失焦（原 `$blur`）。
    pub fn blur(&mut self) {
        self.blurred = true;
    }

    /// 回车输入事件（原 `searchInputKey`）。
    pub fn search_input_key(&self) -> String {
        self.search_key.clone()
    }
}
