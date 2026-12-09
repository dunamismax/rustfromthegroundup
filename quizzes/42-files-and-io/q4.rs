use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let missing = std::env::temp_dir().join("rftgu-quiz-definitely-missing-42.txt");
    match File::open(&missing) {
        Ok(_) => println!("opened"),
        Err(e) if e.kind() == ErrorKind::NotFound => println!("not found"),
        Err(_) => println!("other error"),
    }
}
