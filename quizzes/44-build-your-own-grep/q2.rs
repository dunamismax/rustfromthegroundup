use std::io::{self, IsTerminal};

fn main() {
    if io::stdout().is_terminal() {
        println!("colored");
    } else {
        println!("plain");
    }
}
