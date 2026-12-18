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
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    String::from_utf8(buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// 将字符串写入文件（覆盖/创建）（原 `utils.FileSaveString`）。
pub fn file_save_string(abs_path: &str, resp_data: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(abs_path)?;
    let bytes = resp_data.as_bytes();
    let mut written = 0usize;
    while written < bytes.len() {
        let n = file.write(&bytes[written..])?;
        if n == 0 {
            break;
        }
        written += n;
    }
    Ok(())
}

/// 删除文件（原 `os.Remove`）。
pub fn remove_file(abs_path: &str) -> std::io::Result<()> {
    std::fs::remove_file(abs_path)
}
