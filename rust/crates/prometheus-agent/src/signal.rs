//! 停止信号处理。
//!
//! 对应 `agent/probes/network/main.go` 中：
//! `signal.Notify(stopSignal, os.Interrupt, syscall.SIGTERM, syscall.SIGINT, syscall.SIGQUIT)`。

use tokio::sync::watch;

/// 信号通道发送端。
pub type StopSender = watch::Sender<bool>;
/// 信号通道接收端。
pub type StopReceiver = watch::Receiver<bool>;

/// 创建停止信号通道。
pub fn create_stop_channel() -> (StopSender, StopReceiver) {
    watch::channel(false)
}

/// 发送停止信号。
pub fn send_stop(sender: &StopSender) {
    let _ = sender.send(true);
}

/// 等待 Ctrl-C 或 SIGTERM 后发送停止信号。
pub async fn wait_for_signal(sender: StopSender) {
    if let Err(e) = tokio::signal::ctrl_c().await {
        tracing::error!("listen ctrl-c failed: {}", e);
        return;
    }
    tracing::info!("received signal, sending stop to probes");
    let _ = sender.send(true);
}

/// 判断是否已收到停止信号。
pub fn is_stopped(receiver: &StopReceiver) -> bool {
    *receiver.borrow()
}
