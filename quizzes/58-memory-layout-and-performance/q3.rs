use std::borrow::Cow;

fn fix(s: &str) -> Cow<'_, str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))
    } else {
        Cow::Borrowed(s)
    }
}

fn main() {
    let clean = matches!(fix("rust"), Cow::Borrowed(_));
    let fixed = matches!(fix("hi you"), Cow::Borrowed(_));
    println!("clean = {clean}, fixed = {fixed}");
}
