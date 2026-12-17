//! 通用表格组件基础逻辑（对应 `web/src/components/PmTable.vue` 的状态与数据获取）。
//!
//! 负责分页（page: total/currentPage/pageSize）、模糊搜索（all_hosts / keyWord）、
//! 全量数据加载（getAllData）以及搜索参数组织。

use std::collections::HashMap;

use serde_json::Value;

use crate::components::pmtable_selection::SelectionState;

/// 表格行（原 `interface Idata { id: number; [propName: string]: any }`）。
#[derive(Debug, Clone, Default)]
pub struct TableRow {
    pub id: i64,
    pub ip: String,
    pub raw: Value,
}

impl TableRow {
    /// 从 JSON 值构造。
    pub fn from_value(v: &Value) -> Self {
        Self {
            id: v.get("id").and_then(|id| id.as_i64()).unwrap_or(0),
            ip: v
                .get("ip")
                .and_then(|ip| ip.as_str())
                .unwrap_or("")
                .to_string(),
            raw: v.clone(),
        }
    }
}

/// 分页状态（原 `page` reactive）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageState {
    pub total: i64,
    pub current_page: i64,
    pub page_size: i64,
    pub small: bool,
    pub background: bool,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            total: 0,
            current_page: 1,
            page_size: 20,
            small: true,
            background: true,
        }
    }
}

impl PageState {
    /// 页大小选项（原 `:page-sizes="[20, 25, 50, 75, 100]"`）。
    pub fn page_sizes() -> [i64; 5] {
        [20, 25, 50, 75, 100]
    }
}

/// 表格组件状态。
#[derive(Debug, Clone)]
pub struct PmTable {
    pub show_check: bool,
    pub show_search: bool,
    pub loading: bool,
    pub table_data: Vec<TableRow>,
    pub all_hosts: Vec<TableRow>,
    pub page: PageState,
    pub key_word: String,
    pub current_num: usize,
    pub search_params: HashMap<String, Value>,
    pub selection: SelectionState,
}

impl Default for PmTable {
    fn default() -> Self {
        Self {
            show_check: true,
            show_search: true,
            loading: false,
            table_data: Vec::new(),
            all_hosts: Vec::new(),
            page: PageState::default(),
            key_word: String::new(),
            current_num: 0,
            search_params: HashMap::new(),
            selection: SelectionState::default(),
        }
    }
}

impl PmTable {
    /// 搜索参数变体（原 `props.getData({ page, size, ...search_params })`）。
    pub fn build_query_params(&self) -> HashMap<String, Value> {
        let mut params = self.search_params.clone();
        params.insert("page".to_string(), Value::from(self.page.current_page));
        params.insert("size".to_string(), Value::from(self.page.page_size));
        params
    }

    /// 全量查询参数（原 `{ paged: "false", ...search_params }`）。
    pub fn build_all_query_params(&self) -> HashMap<String, Value> {
        let mut params = self.search_params.clone();
        params.insert("paged".to_string(), Value::from("false"));
        params
    }

    /// 实现分页表数据加载（原 `getTableData`）：更新 total / currentNum。
    pub fn apply_page_response(&mut self, rows: Vec<Value>, total: i64) {
        self.table_data = rows.iter().map(TableRow::from_value).collect();
        self.current_num = self.table_data.len();
        self.page.total = total;
        self.loading = false;
    }

    /// 全部数据加载（原 `getAllData`）。
    pub fn apply_all_data(&mut self, rows: Vec<Value>, total: i64) {
        self.all_hosts = rows.iter().map(TableRow::from_value).collect();
        self.page.total = total;
    }

    /// 模糊搜索过滤（原 `querySearch` / `createFilter`，忽略大小写前缀匹配 ip）。
    pub fn query_search(&self, query_string: &str) -> Vec<TableRow> {
        if query_string.is_empty() {
            return self.all_hosts.clone();
        }
        let lower = query_string.to_lowercase();
        self.all_hosts
            .iter()
            .filter(|host| host.ip.to_lowercase().starts_with(&lower))
            .cloned()
            .collect()
    }

    /// 搜索事件（原 `handleSearch`）：重置页码、清空选择、记录参数。
    pub fn handle_search(&mut self, params: HashMap<String, Value>) {
        self.page.current_page = 1;
        self.selection.reset_all();
        self.table_data.clear();
        self.all_hosts.clear();
        self.search_params = params;
        self.loading = true;
    }

    /// IP 搜索（原 `handleIpSearch`）。
    pub fn handle_ip_search(&mut self, item: Option<&str>) {
        if let Some(ip) = item {
            self.key_word = ip.to_string();
        }
        let mut params = HashMap::new();
        params.insert("search".to_string(), Value::from(self.key_word.clone()));
        self.search_params = params;
        self.loading = true;
        self.current_num = 0;
        self.page.current_page = 1;
        self.selection.reset_all();
    }

    /// 刷新（原 `handleRefresh`）。
    pub fn handle_refresh(&mut self) {
        self.loading = true;
        self.selection.reset_all();
        self.page.current_page = 1;
        self.key_word.clear();
        let mut params = HashMap::new();
        params.insert("search".to_string(), Value::from(""));
        self.search_params = params;
    }
}
