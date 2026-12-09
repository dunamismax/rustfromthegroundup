struct SamePair<T>(T, T);

fn main() {
    let pair = SamePair(1, "two");
    println!("{} {}", pair.0, pair.1);
}
