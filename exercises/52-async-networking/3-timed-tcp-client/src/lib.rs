//! # Exercise 3: Timed Single-Line TCP Client
//!
//! Write `pub async fn request_line(addr: SocketAddr, line: &str, deadline: Duration) -> std::io::Result<String>`:
//! - Wrap the full connect + send + read exchange in `tokio::time::timeout(deadline, ...)`,
//!   converting an elapsed timeout into `io::Error::new(io::ErrorKind::TimedOut, "request timed out")`.
//! - Send `"{line}\n"` and flush, read one reply line with `BufReader::read_line`,
//!   return `UnexpectedEof` if the peer closes without replying, and return the
//!   reply trimmed of trailing `\r` and `\n`.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

pub async fn request_line(addr: SocketAddr, line: &str, deadline: Duration) -> io::Result<String> {
    let _ = (addr, line, deadline);
    todo!()
}
