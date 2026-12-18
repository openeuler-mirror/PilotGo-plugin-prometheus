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

