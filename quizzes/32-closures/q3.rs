fn main() {
    let word = String::from("rust");
    let consume = || {
        let taken = word;
        taken.len()
    };
    println!("{}", consume());
    println!("{}", consume());
}
