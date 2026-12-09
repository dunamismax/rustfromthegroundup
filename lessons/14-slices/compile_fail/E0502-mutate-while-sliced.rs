// Compiler-error example for Lesson 14 (E0502).
//
// What is wrong: `word` is a string slice (`&str`) borrowing bytes inside
// `sentence`. Calling `sentence.clear()` requires a mutable borrow (`&mut
// sentence`) while the shared slice `word` is still used afterward on the
// `println!` line. Clearing `sentence` would invalidate the bytes `word`
// points to, so the borrow checker rejects it with error E0502.
//
// Fix: finish every use of `word` BEFORE mutating `sentence` (for example,
// print `word` before calling `sentence.clear()`).

fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b' ' {
            return &text[..index];
        }
        index += 1;
    }
    text
}

fn main() {
    let mut sentence = String::from("hello world");
    let word = first_word(&sentence);
    sentence.clear();
    println!("first word: {word}");
}
