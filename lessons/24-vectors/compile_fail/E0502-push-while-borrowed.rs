// Deliberate compile error E0502: pushing to a `Vec` while an immutable
// reference to one of its elements is still in use.
// Fix: copy or finish using `first` BEFORE calling `scores.push(40)`.

fn main() {
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];
    scores.push(40);
    println!("first score: {first}");
}
