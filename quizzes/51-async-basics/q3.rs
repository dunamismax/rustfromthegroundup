async fn compute() -> i32 {
    10
}

fn main() {
    let x = compute().await;
    println!("{x}");
}
