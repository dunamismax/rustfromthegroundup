use std::time::Duration;
use tokio::time::timeout;
use x53_3_broadcast_fanout::fanout_messages;

#[tokio::test]
async fn zero_subscribers_returns_empty() {
    let out = timeout(Duration::from_secs(5), fanout_messages(0, &["hi"]))
        .await
        .expect("timeout");
    assert!(out.is_empty());
}

#[tokio::test]
async fn every_subscriber_receives_all_messages_in_order() {
    let msgs = ["joined", "hello", "goodbye"];
    let out = timeout(Duration::from_secs(5), fanout_messages(3, &msgs))
        .await
        .expect("fanout should finish within timeout");

    let expected = vec![
        "joined".to_string(),
        "hello".to_string(),
        "goodbye".to_string(),
    ];
    assert_eq!(out.len(), 3, "expected 3 subscriber transcripts");
    for (idx, transcript) in out.iter().enumerate() {
        assert_eq!(
            transcript, &expected,
            "subscriber #{idx} should receive every broadcast message in order"
        );
    }
}
