fn main() {
    let taken = ["Ada", "Bob"];
    let candidate = "ada";
    let duplicate = taken.iter().any(|n| n.eq_ignore_ascii_case(candidate));
    println!("duplicate = {duplicate}");
}
