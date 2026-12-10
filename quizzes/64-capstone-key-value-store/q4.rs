fn main() {
    let args = "msg hello from rust";
    if let Some((key, value)) = args.split_once(' ') {
        println!("key = {key:?}, value = {value:?}");
    }
}
