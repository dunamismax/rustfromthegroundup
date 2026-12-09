fn main() {
    let arg = "--repeat=3";
    if let Some((key, val)) = arg.strip_prefix("--").and_then(|s| s.split_once('=')) {
        println!("key={key}, val={val}");
    } else {
        println!("missing");
    }
}
