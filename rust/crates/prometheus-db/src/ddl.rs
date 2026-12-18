//! DDL 与索引语句常量。
//!
//! 对应 db.go 中 `ensureDatabase` 的建库语句，以及模型结构体上的唯一索引声明。

use crate::schema::{
    TABLE_ALERT, TABLE_PROMETHEUS_TARGET, TABLE_RULE, TABLE_RULE_TARGET,
};

/// 建库语句前缀（原 `ensureDatabase` 中的 `creatDataBase`）。
pub const CREATE_DATABASE_PREFIX: &str = "CREATE DATABASE IF NOT EXISTS ";
/// 建库字符集与排序规则后缀。
pub const CREATE_DATABASE_SUFFIX: &str = " DEFAULT CHARSET utf8 COLLATE utf8_general_ci";

/// 拼接建库语句。
pub fn create_database_sql(database: &str) -> String {
    format!("{}{}{}", CREATE_DATABASE_PREFIX, database, CREATE_DATABASE_SUFFIX)
}

/// 删除规则及其机器的级联约束说明。
pub fn rule_target_cascade_constraint() -> String {
    format!(
        "ALTER TABLE `{}` ADD CONSTRAINT fk_rule_target_rule FOREIGN KEY (rule_id) REFERENCES `{}` (id) ON DELETE CASCADE",
        TABLE_RULE_TARGET, TABLE_RULE
    )
