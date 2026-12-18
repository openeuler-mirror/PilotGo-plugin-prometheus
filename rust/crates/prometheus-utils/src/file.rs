//! 文件读写工具。
//!
//! 对应 `server/utils/file.go` 的 `IsFileExist` / `FileReadString` / `FileSaveString`。

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

/// 判断文件是否存在（原 `utils.IsFileExist`）。
pub fn is_file_exist(abs_path: &str) -> bool {
    Path::new(abs_path).exists()
}

/// 读取文件全部内容为字符串（原 `utils.FileReadString`）。
pub fn file_read_string(abs_path: &str) -> std::io::Result<String> {
    let mut file = File::open(abs_path)?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
