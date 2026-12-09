use x46_3_filtered_task_view::{Priority, Task, prioritized_view};

#[test]
fn filters_and_sorts_by_descending_priority_then_ascending_id() {
    let tasks = vec![
        Task {
            id: 1,
            title: String::from("low pending"),
            priority: Priority::Low,
            done: false,
        },
        Task {
            id: 2,
            title: String::from("high done"),
            priority: Priority::High,
            done: true,
        },
        Task {
            id: 3,
            title: String::from("normal pending"),
            priority: Priority::Normal,
            done: false,
        },
        Task {
            id: 4,
            title: String::from("high pending later"),
            priority: Priority::High,
            done: false,
        },
        Task {
            id: 5,
            title: String::from("high pending newest"),
            priority: Priority::High,
            done: false,
        },
    ];

    let view = prioritized_view(&tasks, true, Priority::Normal);
    let ids: Vec<u64> = view.iter().map(|t| t.id).collect();
    assert_eq!(
        ids,
        vec![4, 5, 3],
        "expected pending tasks >= Normal sorted by High(4, 5) then Normal(3)"
    );

    let all_high = prioritized_view(&tasks, false, Priority::High);
    let all_ids: Vec<u64> = all_high.iter().map(|t| t.id).collect();
    assert_eq!(all_ids, vec![2, 4, 5]);
}
