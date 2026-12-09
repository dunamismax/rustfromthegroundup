use std::sync::mpsc;

fn main() {
    let (tx, _rx) = mpsc::channel();
    let msg = String::from("owned");
    tx.send(msg).expect("send");
    println!("{msg}");
}
