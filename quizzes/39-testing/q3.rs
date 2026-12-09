#[cfg(test)]
mod helpers {
    pub fn answer() -> i32 {
        42
    }
}

fn main() {
    println!("{}", helpers::answer());
}
