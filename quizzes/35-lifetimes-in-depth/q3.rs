fn pick_first<'a, 'b>(a: &'a str, _b: &'b str) -> &'a str {
    a
}

fn main() {
    let outer = String::from("outer");
    let kept;
    {
        let inner = String::from("inner");
        kept = pick_first(&outer, &inner);
    }
    println!("{kept}");
}
