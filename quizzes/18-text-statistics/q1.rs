fn longest(text: &str) -> &str {
    let mut best = "";
    for word in text.split_whitespace() {
        if word.len() > best.len() {
            best = word;
        }
    }
    best
}

fn main() {
    let text = String::from("rust ownership slices");
    let best = longest(&text);
    println!("{best}");
}
