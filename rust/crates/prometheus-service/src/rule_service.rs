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

/// 新增规则（原 `service.AddRule`）。
pub fn add_rule(alert_item: &Rule) -> Result<()> {
    let alert_label = new_uuid_like();

    // 验证新增配置是否有误。
    ruleyaml::testing_update_rule(&test_data_join_to_yaml(alert_item, &alert_label))?;

    // 更新 yaml 文件。
    let yaml_content = add_rule_data_join_to_yaml(alert_item, &alert_label)?;
    ruleyaml::update_alert_yml(&yaml_content)?;

    let mut save = alert_item.clone();
    save.alert_label = alert_label;
    if let Err(err) = save_rule_list(&save) {
        if err.is_duplicate_key() {
            return Err(AppError::biz("请勿重复添加告警规则"));
        }
        return Err(err);
    }
    Ok(())
}

/// 删除规则（原 `service.DeleteRuleList`）。
pub fn delete_rule_list(record_id: &str) -> Result<()> {
    let yaml_content = delete_rule_data_join_to_yaml(record_id)?;
    ruleyaml::update_alert_yml(&yaml_content)?;
    rule_mutate::delete_rule(record_id)?;
    Ok(())
}

/// 更新规则（原 `service.UpdateRule`）。
pub fn update_rule(item: &Rule) -> Result<()> {
    // 验证编辑的配置是否有误。
    ruleyaml::testing_update_rule(&test_data_join_to_yaml(item, &item.alert_label))?;

    let yaml_content = update_rule_data_join_to_yaml(item)?;
    ruleyaml::update_alert_yml(&yaml_content)?;

    if let Err(err) = rule_mutate::update_rule(item.id, item) {
        if err.is_duplicate_key() {
            return Err(AppError::biz("请确认该规则是否存在或已做修改"));
        }
        return Err(err);
    }
    Ok(())
}
