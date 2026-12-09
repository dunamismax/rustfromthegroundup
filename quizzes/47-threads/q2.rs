use std::thread;

fn main() {
    let msg = String::from("hi");
    let handle = thread::spawn(|| {
        println!("{msg}");
    });
    handle.join().expect("thread should finish");
}
