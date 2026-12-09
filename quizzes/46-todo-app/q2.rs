struct Task {
    id: u64,
    done: bool,
}

fn main() {
    let mut tasks = vec![
        Task { id: 1, done: false },
        Task { id: 2, done: true },
        Task { id: 3, done: false },
    ];
    tasks.retain(|t| !t.done);
    let ids: Vec<u64> = tasks.iter().map(|t| t.id).collect();
    println!("remaining = {ids:?}");
}
