//! 规则业务编排（对应 `server/service/ruleservice.go` 的 Add/Delete/Update）。
//!
//! 流程：生成/复用 label → 生成测试 yaml 并校验 → 重建完整 rules yaml →
//! 备份/写入/重启 prometheus（失败回滚）→ 持久化数据库。

use prometheus_common::{AppError, Result};
use prometheus_dao::rule_mutate;
use prometheus_dao::rule_save::save_rule_list;
use prometheus_model::Rule;
use prometheus_utils::string::new_uuid_like;

use crate::prometheus::ruleyaml;
use crate::rule_yaml_add::add_rule_data_join_to_yaml;
use crate::rule_yaml_delete::delete_rule_data_join_to_yaml;
use crate::rule_yaml_test::test_data_join_to_yaml;
use crate::rule_yaml_update::update_rule_data_join_to_yaml;
