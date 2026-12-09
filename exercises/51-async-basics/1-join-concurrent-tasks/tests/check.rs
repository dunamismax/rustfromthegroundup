use std::time::Duration;
use tokio::time::timeout;
use x51_1_join_concurrent_tasks::sum_squares_tasks;

#[tokio::test]
async fn empty_input_returns_zero() {
    let total = timeout(Duration::from_secs(5), sum_squares_tasks(Vec::new()))
        .await
        .expect("empty input should not time out");
    assert_eq!(total, 0, "expected 0 for empty input");
}

#[tokio::test]
async fn sums_squares_across_spawned_tasks() {
    let total = timeout(
        Duration::from_secs(5),
        sum_squares_tasks(vec![1, 2, 3, 4, 5]),
    )
    .await
    .expect("tasks should complete within timeout");
    assert_eq!(
        total, 55,
        "expected 1 + 4 + 9 + 16 + 25 = 55 across spawned tasks"
    );
}
