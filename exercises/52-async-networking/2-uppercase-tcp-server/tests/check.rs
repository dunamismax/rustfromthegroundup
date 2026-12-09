use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;
use x52_2_uppercase_tcp_server::start_uppercase_server;

#[tokio::test]
async fn uppercases_lines_from_multiple_clients_and_shuts_down_cleanly() {
    let (addr, shutdown_tx, server_handle) =
        timeout(Duration::from_secs(5), start_uppercase_server())
            .await
            .expect("server start timed out")
            .expect("server should bind");

    let mut stream = TcpStream::connect(addr).await.expect("connect");
    stream
        .write_all(b"hello\r\nrust 2024\n")
        .await
        .expect("write");
    stream.flush().await.expect("flush");
    stream.shutdown().await.expect("shutdown write");

    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    let mut second = String::new();
    timeout(Duration::from_secs(5), reader.read_line(&mut first))
        .await
        .expect("first read timeout")
        .expect("first read");
    timeout(Duration::from_secs(5), reader.read_line(&mut second))
        .await
        .expect("second read timeout")
        .expect("second read");

    assert_eq!(first, "HELLO\n", "expected uppercased first line");
    assert_eq!(second, "RUST 2024\n", "expected uppercased second line");

    let _ = shutdown_tx.send(true);
    timeout(Duration::from_secs(5), server_handle)
        .await
        .expect("server should exit within timeout after shutdown signal")
        .expect("server task should not panic");
}
