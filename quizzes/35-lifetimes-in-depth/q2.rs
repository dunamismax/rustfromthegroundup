struct View<'a> {
    text: &'a str,
}

fn main() {
    let view;
    {
        let source = String::from("hello");
        view = View { text: &source };
    }
    println!("{}", view.text);
}
