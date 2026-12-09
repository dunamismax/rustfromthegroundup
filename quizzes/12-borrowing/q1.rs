fn append_bang(text: &String) {
    text.push_str("!");
}

fn main() {
    let mut greeting = String::from("Hello");
    append_bang(&greeting);
    println!("{greeting}");
}
