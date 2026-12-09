//! End-to-end integration tests for Lesson 53's async multi-client chat server.
//!
//! Zero sleeps are used for synchronization: every step awaits an explicit
//! protocol reply guarded by `ChatClient`'s 5-second timeout.

use l53_chat_server::server::ChatServer;
use l53_chat_server::{ChatClient, run_demo_session};

#[tokio::test]
async fn three_clients_nicknames_broadcast_and_disconnects() {
    let server = ChatServer::start("127.0.0.1:0")
        .await
        .expect("server should bind to ephemeral port");
    let addr = server.addr();

    // 1. Connect three clients in sequence and confirm welcomes + join notices.
    let mut ada = ChatClient::connect(addr).await.expect("ada connect");
    assert_eq!(
        ada.next_line().await.expect("ada welcome"),
        "* welcome guest-1"
    );

    let mut bob = ChatClient::connect(addr).await.expect("bob connect");
    assert_eq!(
        bob.next_line().await.expect("bob welcome"),
        "* welcome guest-2"
    );
    assert_eq!(
        ada.next_line().await.expect("ada sees bob join"),
        "* guest-2 joined"
    );

    let mut cara = ChatClient::connect(addr).await.expect("cara connect");
    assert_eq!(
        cara.next_line().await.expect("cara welcome"),
        "* welcome guest-3"
    );
    assert_eq!(
        ada.next_line().await.expect("ada sees cara join"),
        "* guest-3 joined"
    );
    assert_eq!(
        bob.next_line().await.expect("bob sees cara join"),
        "* guest-3 joined"
    );

    // 2. Rename all three clients and verify case-insensitive duplicate & invalid checks.
    ada.send_line("/nick ada").await.expect("ada nick");
    assert_eq!(
        ada.next_line().await.expect("ada nick ack"),
        "* nick changed to ada"
    );
    assert_eq!(
        bob.next_line().await.expect("bob sees ada nick"),
        "* guest-1 is now ada"
    );
    assert_eq!(
        cara.next_line().await.expect("cara sees ada nick"),
        "* guest-1 is now ada"
    );

    // Duplicate nickname (different case) must be rejected cleanly.
    bob.send_line("/nick ADA").await.expect("bob dup nick");
    assert_eq!(
        bob.next_line().await.expect("bob dup err"),
        "! error: nickname 'ADA' is already taken"
    );

    // Invalid nickname with spaces must be rejected cleanly.
    bob.send_line("/nick bad name")
        .await
        .expect("bob invalid nick");
    assert!(
        bob.next_line()
            .await
            .expect("bob invalid err")
            .starts_with("! error:")
    );

    bob.send_line("/nick bob").await.expect("bob valid nick");
    assert_eq!(
        bob.next_line().await.expect("bob nick ack"),
        "* nick changed to bob"
    );
    assert_eq!(
        ada.next_line().await.expect("ada sees bob nick"),
        "* guest-2 is now bob"
    );
    assert_eq!(
        cara.next_line().await.expect("cara sees bob nick"),
        "* guest-2 is now bob"
    );

    cara.send_line("/nick cara").await.expect("cara nick");
    assert_eq!(
        cara.next_line().await.expect("cara nick ack"),
        "* nick changed to cara"
    );
    assert_eq!(
        ada.next_line().await.expect("ada sees cara nick"),
        "* guest-3 is now cara"
    );
    assert_eq!(
        bob.next_line().await.expect("bob sees cara nick"),
        "* guest-3 is now cara"
    );

    // 3. `/who` reports sorted online roster.
    ada.send_line("/who").await.expect("ada who");
    assert_eq!(
        ada.next_line().await.expect("ada who reply"),
        "* online: ada, bob, cara"
    );

    // 4. Broadcast messages reach every OTHER client with the sender's nickname.
    ada.send_line("hello everyone").await.expect("ada say");
    assert_eq!(
        bob.next_line().await.expect("bob hears ada"),
        "[ada] hello everyone"
    );
    assert_eq!(
        cara.next_line().await.expect("cara hears ada"),
        "[ada] hello everyone"
    );

    bob.send_line("hi ada and cara").await.expect("bob say");
    assert_eq!(
        ada.next_line().await.expect("ada hears bob"),
        "[bob] hi ada and cara"
    );
    assert_eq!(
        cara.next_line().await.expect("cara hears bob"),
        "[bob] hi ada and cara"
    );

    // 5. Graceful `/quit` disconnect broadcasts leave notice to remaining clients.
    cara.send_line("/quit").await.expect("cara quit");
    assert_eq!(cara.next_line().await.expect("cara bye"), "* bye");
    drop(cara);
    assert_eq!(
        ada.next_line().await.expect("ada sees cara left"),
        "* cara left"
    );
    assert_eq!(
        bob.next_line().await.expect("bob sees cara left"),
        "* cara left"
    );

    // 6. Abrupt socket drop (EOF without `/quit`) also broadcasts leave notice.
    drop(bob);
    assert_eq!(
        ada.next_line().await.expect("ada sees bob left"),
        "* bob left"
    );

    ada.send_line("/who").await.expect("ada who after leaves");
    assert_eq!(
        ada.next_line().await.expect("ada final roster"),
        "* online: ada"
    );

    drop(ada);
    server
        .shutdown()
        .await
        .expect("graceful shutdown should succeed");
}

#[tokio::test]
async fn demo_session_runs_deterministically() {
    let lines = run_demo_session()
        .await
        .expect("demo session should succeed");
    assert!(
        lines
            .iter()
            .any(|l| l == "bob heard: [ada] Hello from Rust!")
    );
    assert!(lines.iter().any(|l| l == "ada saw leave: * bob left"));
}
