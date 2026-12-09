fn main() {
    let r: &str;
    {
        let inner = String::from("hi");
        r = inner.as_str();
    }
    println!("{r}");
}
