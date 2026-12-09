fn main() {
    let line = "/nick   ada  ";
    if let Some(rest) = line.strip_prefix("/nick") {
        println!("nick = {:?}", rest.trim());
    }
}
