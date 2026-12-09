fn main() {
    let msg = String::from("hi");
    let r1 = &msg;
    let r2 = &msg;
    println!("{r1} {r2}");
}
