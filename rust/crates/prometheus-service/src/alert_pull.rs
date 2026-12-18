//! 告警拉取与周期同步。
//!
//! 对应 `server/service/alertservice.go` 的 `PullAlert` 与 `pullAlert`：
//! 启动时以数据库旧告警为基准同步一次，随后每 30 秒拉取 Prometheus 告警并增量同步。
//! `ruleyaml::SetDelayTicker` 为 true 时跳过一次轮询（重启 prometheus 后等待恢复）。

use std::sync::atomic::Ordering;
use std::time::Duration;

use prometheus_common::{AppError, Result};
use prometheus_config::config;
use prometheus_dao::alert_save::query_complete_alerts;
use prometheus_model::{AlertResponse, AlertsResponse};

use crate::alert_sync::{process_alerts_db, process_alerts_remote};
use crate::prometheus::ruleyaml::SET_DELAY_TICKER;

/// 从 Prometheus 拉取告警并启动 30s 轮询任务（原 `service.PullAlert`）。
pub async fn pull_alert() -> Result<()> {
    let alert_dao = query_complete_alerts()?;
    let prev_alerts = pull_alert_once().await?;
    process_alerts_db(alert_dao, &prev_alerts)?;

    tokio::spawn(async move {
        let mut prev = prev_alerts;
        let mut ticker = tokio::time::interval(Duration::from_secs(30));
        loop {
            ticker.tick().await;
            if SET_DELAY_TICKER.load(Ordering::SeqCst) {
                SET_DELAY_TICKER.store(false, Ordering::SeqCst);
                continue;
            }
            match pull_alert_once().await {
                Ok(alert_list) => {
                    if let Err(e) = process_alerts_remote(&prev, &alert_list) {
                        tracing::error!("process alerts failed: {}", e);
                    }
                    prev = alert_list;
                }
                Err(e) => {
                    tracing::error!("Error pull alerts from prometheus: {}", e);
                }
            }
        }
    });
    Ok(())
}

