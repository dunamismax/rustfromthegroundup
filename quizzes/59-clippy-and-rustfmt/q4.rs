fn parse_port(raw: Option<&str>) -> Option<u16> {
    raw.and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&p| p > 0)
}

fn main() {
    let port = parse_port(Some(" 8080 "));
    let none = parse_port(Some("0"));
    println!("port = {port:?}, none = {none:?}");
}
