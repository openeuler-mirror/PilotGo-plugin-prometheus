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
