//! SQL 条件片段构造。
//!
//! 保留原 `server/dao/alert.go` 中各处 `Where(...)` / `Order("id desc")` /
//! `to_timestamp(...)` 的 SQL 语义，便于切换真实 MySQL 驱动。

use prometheus_model::AlertTime;

/// 比较操作符。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlOp {
    Eq,
    Like,
    NotEq,
    Ge,
    Le,
}

impl SqlOp {
    /// 返回 SQL 运算符文本。
    pub fn as_str(&self) -> &'static str {
        match self {
            SqlOp::Eq => "=",
            SqlOp::Like => "LIKE",
            SqlOp::NotEq => "!=",
            SqlOp::Ge => ">=",
            SqlOp::Le => "<=",
        }
    }
}

/// 单个 where 条件。
#[derive(Debug, Clone)]
pub struct WhereClause {
    pub column: String,
    pub op: SqlOp,
    pub value: String,
}

impl WhereClause {
    /// 构造条件。
    pub fn new(column: &str, op: SqlOp, value: &str) -> Self {
        Self {
            column: column.to_string(),
            op,
            value: value.to_string(),
        }
    }

    /// 渲染为 SQL 条件字符串（参数以引号包裹仅作展示）。
    pub fn to_sql(&self) -> String {
        format!("{} {} '{}'", self.column, self.op.as_str(), self.value)
    }
}

/// 告警查询的固定基础条件。
pub const ALERT_END_EMPTY: &str = "alert_end_time = ''";
/// 待处理分支 A 条件。
pub const ALERT_WAIT_PART_A: &str = "alert_end_time != '' AND handle_state = '已确认'";
/// 待处理分支 B 条件。
pub const ALERT_WAIT_PART_B: &str = "alert_end_time != '' AND handle_state = '待确认'";
/// 已完成条件。
pub const ALERT_COMPLETED: &str = "handle_state = '已完成'";

/// 根据过滤参数构造通用 where 条件列表（原 `queryFromDB`）。
pub fn build_alert_where_clauses(
    name_filter: &str,
    ip_filter: &str,
    level_filter: &str,
    state_filter: &str,
    start_range: &AlertTime,
    end_range: &AlertTime,
) -> Vec<String> {
    let mut clauses = Vec::new();
    if !name_filter.is_empty() {
        clauses.push(format!("alert_name LIKE '%{}%'", name_filter));
    }
    if !ip_filter.is_empty() {
        clauses.push(format!("ip LIKE '%{}%'", ip_filter));
    }
    if !level_filter.is_empty() {
        clauses.push(format!("alert_level = '{}'", level_filter));
    }
    if !state_filter.is_empty() {
        clauses.push(format!("handle_state = '{}'", state_filter));
    }
    if start_range.is_complete() {
        clauses.push(format!(
            "to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') >= '{}' AND to_timestamp(alert_time, 'YYYY-MM-DD HH24:MI:SS') <= '{}'",
            start_range.start, start_range.end
        ));
    }
    if end_range.is_complete() {
        clauses.push(format!(
            "to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') >= '{}' AND to_timestamp(alert_end_time, 'YYYY-MM-DD HH24:MI:SS') <= '{}'",
            end_range.start, end_range.end
        ));
    }
    clauses
}

/// 拼接 where 条件为 SQL。
pub fn render_where(clauses: &[String]) -> String {
    if clauses.is_empty() {
        "1 = 1".to_string()
    } else {
        clauses.join(" AND ")
    }
}
