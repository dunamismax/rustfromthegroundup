fn main() {
    let mut hits = 0;
    let mut bump = || {
        hits += 1;
    };
    bump();
    bump();
    println!("hits = {hits}");
}
