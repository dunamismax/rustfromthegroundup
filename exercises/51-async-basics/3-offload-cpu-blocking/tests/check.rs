use std::time::Duration;
use tokio::time::timeout;
use x51_3_offload_cpu_blocking::count_primes_async;

#[tokio::test]
async fn small_and_edge_limits() {
    assert_eq!(
        timeout(Duration::from_secs(5), count_primes_async(0))
            .await
            .expect("timeout"),
        0
    );
    assert_eq!(
        timeout(Duration::from_secs(5), count_primes_async(1))
            .await
            .expect("timeout"),
        0
    );
    assert_eq!(
        timeout(Duration::from_secs(5), count_primes_async(2))
            .await
            .expect("timeout"),
        1,
        "2 is the smallest prime"
    );
}

#[tokio::test]
async fn counts_primes_up_to_1000() {
    let count = timeout(Duration::from_secs(5), count_primes_async(1_000))
        .await
        .expect("spawn_blocking task should finish quickly");
    assert_eq!(count, 168, "there are 168 prime numbers in 2..=1000");
}
