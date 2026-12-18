//! 统一错误类型。
//!
//! 对应 Go 版各层直接返回 `error` / `errors.New(...)` / `fmt.Errorf(...)` 的写法，
//! 用 `thiserror` 收敛为 [`AppError`]，并提供 `Result<T>` 别名。

use thiserror::Error;

/// 应用统一错误。
#[derive(Debug, Error)]
pub enum AppError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("yaml error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
