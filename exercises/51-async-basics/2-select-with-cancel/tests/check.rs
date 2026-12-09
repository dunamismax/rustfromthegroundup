use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;
use x51_2_select_with_cancel::collect_until_cancel;

#[tokio::test]
async fn collects_all_items_until_channel_closes() {
    let (tx, rx) = mpsc::channel(8);
    let (_cancel_tx, cancel_rx) = oneshot::channel();

    tx.send("one".to_string()).await.expect("send 1");
    tx.send("two".to_string()).await.expect("send 2");
    drop(tx);

    let items = timeout(Duration::from_secs(5), collect_until_cancel(rx, cancel_rx))
        .await
        .expect("should exit cleanly when tx drops");
    assert_eq!(items, vec!["one", "two"]);
}

#[tokio::test]
async fn stops_immediately_when_cancel_fires() {
    let (_tx, rx) = mpsc::channel::<String>(8);
    let (cancel_tx, cancel_rx) = oneshot::channel();
    cancel_tx.send(()).expect("send cancel");

    let items = timeout(Duration::from_secs(5), collect_until_cancel(rx, cancel_rx))
        .await
        .expect("should exit immediately when cancel signal is sent");
    assert!(
        items.is_empty(),
        "expected empty Vec when cancel fires before any messages arrive"
    );
}
