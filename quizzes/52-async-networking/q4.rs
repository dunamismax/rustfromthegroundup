use std::io;

fn main() {
    let err = io::Error::new(io::ErrorKind::TimedOut, "deadline elapsed");
    println!("timed_out = {}", err.kind() == io::ErrorKind::TimedOut);
}
