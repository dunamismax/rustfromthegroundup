fn swap_pair<T>(pair: (T, T)) -> (T, T) {
    (pair.1, pair.0)
}

fn main() {
    let a = swap_pair((1, 2));
    let b = swap_pair(("a", "b"));
    println!("{a:?} {b:?}");
}
