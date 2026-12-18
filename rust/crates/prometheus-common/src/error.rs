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
    #[error("{0}")]
    Biz(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("time parse error: {0}")]
    TimeParse(String),
}

impl AppError {
    /// 构造业务错误（对应 `errors.New`）。
    pub fn biz<S: Into<String>>(msg: S) -> Self {
        AppError::Biz(msg.into())
    }

    /// 构造未找到错误。
    pub fn not_found<S: Into<String>>(msg: S) -> Self {
        AppError::NotFound(msg.into())
    }

    /// 是否为重复键（唯一约束）错误。
    pub fn is_duplicate_key(&self) -> bool {
        self.to_string().contains("重复键违反唯一约束")
    }
}

impl From<String> for AppError {
    fn from(value: String) -> Self {
        AppError::Biz(value)
    }
}

impl From<&str> for AppError {
    fn from(value: &str) -> Self {
        AppError::Biz(value.to_string())
    }
}

/// 公共结果别名。
pub type Result<T> = std::result::Result<T, AppError>;
