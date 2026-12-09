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
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub async fn request_line(addr: SocketAddr, line: &str, deadline: Duration) -> io::Result<String> {
    let exchange = async {
        let mut stream = TcpStream::connect(addr).await?;
        let (read_half, mut write_half) = stream.split();
        let mut reader = BufReader::new(read_half);

        let frame = format!("{line}\n");
        write_half.write_all(frame.as_bytes()).await?;
        write_half.flush().await?;

        let mut reply = String::new();
        let bytes = reader.read_line(&mut reply).await?;
        if bytes == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "peer closed connection before replying",
            ));
        }
        Ok(reply.trim_end_matches(['\r', '\n']).to_string())
    };

    match timeout(deadline, exchange).await {
        Ok(result) => result,
        Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "request timed out")),
    }
}
