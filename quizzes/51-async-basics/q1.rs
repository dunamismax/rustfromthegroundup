async fn say_hi() {
    println!("inside async");
}

fn main() {
    println!("before");
    let _fut = say_hi();
    println!("after");
}
