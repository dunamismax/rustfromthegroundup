fn drop_it(text: String) -> usize {
    text.len()
}

fn main() {
    let s = String::from("rust");
    let view = &s;
    let len = drop_it(s);
    println!("{view} {len}");
}
