// Compile-fail example for Lesson 30: missing trait implementation (`E0277`).
// What is wrong: `PlainNote` does not implement `Summary`, so passing `&note`
// to `print_badge<T: Summary>` fails the trait bound check.
// Fix: implement `Summary` for `PlainNote` with `impl Summary for PlainNote`.

trait Summary {
    fn headline(&self) -> String;
}

struct PlainNote {
    text: String,
}

fn print_badge<T: Summary>(item: &T) {
    println!("[Summary] {}", item.headline());
}

fn main() {
    let note = PlainNote {
        text: String::from("review generics"),
    };
    print_badge(&note);
}
