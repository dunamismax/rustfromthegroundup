macro_rules! twice_naive {
    ($e:expr) => {
        $e + $e
    };
}

fn main() {
    let mut calls = 0;
    let sum = twice_naive!({
        calls += 1;
        calls + 1
    });
    println!("sum = {sum}, calls = {calls}");
}
