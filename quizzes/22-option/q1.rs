fn describe(val: Option<i32>) -> String {
    let Some(v) = val else {
        return String::from("missing");
    };
    format!("{}", v * 2)
}

fn main() {
    println!("{}", describe(None));
    println!("{}", describe(Some(7)));
}
