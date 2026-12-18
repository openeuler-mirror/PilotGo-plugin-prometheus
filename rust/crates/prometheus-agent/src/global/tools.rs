//! 地址转换与连通性检测。
//!
//! 对应 `agent/probes/network/global/tools.go` 的 `IntToIP` 与 `IsAddrValid`。

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// 将本机字节序的 u32 转为 IP 字符串（原 `IntToIP`，使用 `binary.NativeEndian`）。
pub fn int_to_ip(ip_num: u32) -> String {
    let bytes = ip_num.to_ne_bytes();
    let ip = Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]);
    ip.to_string()
}

/// 尝试 TCP 连接判断地址是否可达（原 `IsAddrValid`）。
pub fn is_addr_valid(addr: &str) -> bool {
    let socket_addr: SocketAddr = match addr.parse() {
        Ok(a) => a,
