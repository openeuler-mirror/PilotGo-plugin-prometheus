//! 模型之间的转换与辅助实现。
//!
//! 覆盖 Go 版中分散的字段搬运逻辑：规则 → YAML 规则项、
//! 后端告警 → 前端告警、查询参数解析等。

use crate::alert::Alert;
use crate::alert_response::AlertResponse;
use crate::rule::Rule;
use crate::rule_yaml::AlertRule;
use crate::web_alert::WebAlert;
use crate::web_host::WebHost;

impl From<&Alert> for WebAlert {
    fn from(a: &Alert) -> Self {
        WebAlert {
            id: a.id,
            ip: a.ip.clone(),
            alert_name: a.alert_name.clone(),
            level: a.alert_level.clone(),
