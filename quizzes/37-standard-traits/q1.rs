struct Score(i32);

fn main() {
    let a = Score(2);
    let b = Score(3);
    let sum = a + b;
    println!("{}", sum.0);
}
