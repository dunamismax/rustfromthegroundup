use std::io;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use x52_3_timed_tcp_client::request_line;

#[tokio::test]
async fn receives_trimmed_reply_from_responder() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");

    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("accept");
        let (r, mut w) = stream.split();
        let mut reader = BufReader::new(r);
        let mut line = String::new();
        reader.read_line(&mut line).await.expect("read");
        let reply = format!("got:{}\r\n", line.trim());
        w.write_all(reply.as_bytes()).await.expect("write");
        w.flush().await.expect("flush");
    });

    let reply = request_line(addr, "ping", Duration::from_secs(5))
        .await
        .expect("request should succeed");
    assert_eq!(reply, "got:ping", "expected reply trimmed of CRLF");
    server.await.expect("server join");
}

#[tokio::test]
async fn returns_timed_out_against_silent_peer() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let (done_tx, done_rx) = oneshot::channel::<()>();

    let server = tokio::spawn(async move {
        if let Ok((_stream, _)) = listener.accept().await {
            let _ = done_rx.await;
        }
    });

    let err = request_line(addr, "hello", Duration::from_millis(25))
        .await
        .expect_err("silent peer must trigger a timeout error");
    assert_eq!(
        err.kind(),
        io::ErrorKind::TimedOut,
        "expected io::ErrorKind::TimedOut on elapsed deadline"
    );

    let _ = done_tx.send(());
    server.await.expect("server join");
}
