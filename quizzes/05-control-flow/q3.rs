fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 3 {
            break count * 10;
        }
    };
    println!("{result}");
}
