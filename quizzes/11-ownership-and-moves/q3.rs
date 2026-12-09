fn add_bang(mut s: String) -> String {
    s.push('!');
    s
}

fn main() {
    let msg = String::from("Rust");
    let loud = add_bang(msg);
    println!("{loud}");
}
