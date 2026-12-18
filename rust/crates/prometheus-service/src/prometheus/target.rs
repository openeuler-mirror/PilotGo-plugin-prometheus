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

