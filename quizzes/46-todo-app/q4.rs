use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let path = std::env::temp_dir().join("rftgu-quiz-46-missing.json");
    match File::open(&path) {
        Ok(_) => println!("opened file"),
        Err(e) if e.kind() == ErrorKind::NotFound => println!("default empty store"),
        Err(_) => println!("fatal error"),
    }
}
