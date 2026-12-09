use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone();
    let tx2 = tx;
    let h1 = thread::spawn(move || tx1.send(10).expect("send 1"));
    let h2 = thread::spawn(move || tx2.send(20).expect("send 2"));
    let total: i32 = rx.into_iter().sum();
    h1.join().expect("h1");
    h2.join().expect("h2");
    println!("total = {total}");
}
