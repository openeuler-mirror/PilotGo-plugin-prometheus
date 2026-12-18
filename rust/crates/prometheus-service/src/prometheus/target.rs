//! HTTP 服务发现 targets 生成。
//!
//! 对应 `server/service/prometheus/target.go` 的 `PrometheusTargetsUpdate`：
//! 第一组为数据库中已安装 node_exporter 的目标；随后为每条规则生成
//! 带 `labels.group = alertLabel` 的目标组（端口固定 9100）。

use prometheus_common::Result;
use prometheus_dao::rule_query::query_rules;
use prometheus_dao::target_query::get_prometheus_target;
use prometheus_model::{ObjectLabels, PrometheusObject};

/// 生成 http_sd_configs 响应对象列表（原 `PrometheusTargetsUpdate`）。
pub fn prometheus_targets_update() -> Result<Vec<PrometheusObject>> {
    let mut objects: Vec<PrometheusObject> = Vec::new();

    let dbtarget = get_prometheus_target()?;
    objects.push(PrometheusObject {
        targets: dbtarget,
        labels: ObjectLabels::default(),
    });

    let rule_list = query_rules()?;
    for rule_info in &rule_list {
        let mut query_result: Vec<String> = Vec::new();
        for target_addr in &rule_info.alert_targets {
            query_result.push(format!("{}:9100", target_addr.ip));
        }
        objects.push(PrometheusObject {
            targets: query_result,
            labels: ObjectLabels {
                group: rule_info.alert_label.clone(),
            },
        });
    }

    Ok(objects)
}

/// 统计规则组数量（第一组为全局目标）。
pub fn target_group_count(objects: &[PrometheusObject]) -> usize {
    objects.len()
}
