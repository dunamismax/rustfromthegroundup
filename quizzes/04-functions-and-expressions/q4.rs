fn double(n: i32) -> i32 {
    n * 2
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(double(4), 1));
}
