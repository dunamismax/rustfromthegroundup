// Compiler-error example for Lesson 16 (E0106).
//
// What is wrong: `longer` takes TWO `&str` references and returns a `&str`, so
// lifetime elision cannot tell whether the returned slice borrows from `left`,
// from `right`, or from either one. The compiler rejects the missing lifetime
// specifier with error E0106.
//
// Fix: declare a lifetime parameter `<'a>` and connect both inputs and the
// return value: `fn longer<'a>(left: &'a str, right: &'a str) -> &'a str`.

fn longer(left: &str, right: &str) -> &str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn main() {
    println!("{}", longer("short", "longer"));
}
