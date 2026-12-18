//! 命令执行输出结构。
//!
//! 对应 `server/utils/command.go` 中 `RunCommand` 返回的
//! `(exitStatus, stdoutBuf, stderrBuf, err)` 四元组。

use std::fmt;

/// 命令执行输出。
#[derive(Debug, Clone, Default)]
pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    /// 构造输出。
    pub fn new(exit_code: i32, stdout: String, stderr: String) -> Self {
        Self {
            exit_code,
            stdout,
            stderr,
        }
    }

    /// 是否成功退出（exit_code == 0）。
    pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// 是否成功且 stderr 为空（对应 Go 侧 `exitStatus == 0 && stderrBuf == ""`）。
    pub fn is_clean_success(&self) -> bool {
        self.exit_code == 0 && self.stderr.is_empty()
    }

    /// 去除首尾空白后的 stdout。
    pub fn stdout_trimmed(&self) -> &str {
        self.stdout.trim()
    }
}

impl fmt::Display for CommandOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "exit={} stdout={} stderr={}",
            self.exit_code, self.stdout, self.stderr
        )
    }
}
