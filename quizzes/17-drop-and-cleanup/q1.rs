fn take_first(pair: &(String, i32)) -> String {
    pair.0
}

fn main() {
    let pair = (String::from("rust"), 1);
    let owned = take_first(&pair);
    println!("{owned}");
}
