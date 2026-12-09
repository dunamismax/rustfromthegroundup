use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        tx.send(String::from("cargo")).expect("send");
    });
    let value = rx.recv().expect("recv");
    handle.join().expect("join");
    println!("received: {value}");
}
