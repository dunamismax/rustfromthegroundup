fn main() {
    let fake_args = ["mytool", "notes.txt", "--verbose"];
    if let Some(first) = fake_args.iter().skip(1).next() {
        println!("first user arg = {first}");
    }
}
