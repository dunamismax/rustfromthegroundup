use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    drop(rx);
    match tx.send(99) {
        Ok(()) => println!("sent"),
        Err(err) => println!("disconnected: {}", err.0),
    }
}
