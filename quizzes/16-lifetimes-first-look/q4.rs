fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let outer = String::from("outer text");
    let best: &str;
    {
        let inner = String::from("hi");
        best = longer(&outer, &inner);
    }
    println!("{best}");
}
