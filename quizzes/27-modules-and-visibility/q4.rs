fn answer() -> i32 {
    42
}

mod child {
    pub fn read() -> i32 {
        super::answer()
    }
}

fn main() {
    println!("{}", child::read());
}
