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
