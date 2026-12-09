use std::io::BufRead;

fn sum_lines(reader: impl BufRead) -> i32 {
    let mut total = 0;
    for line in reader.lines() {
        let text = line.expect("in-memory read cannot fail");
        total += text.trim().parse::<i32>().expect("valid integer");
    }
    total
}

fn main() {
    let input: &[u8] = b"10\r\n20\n";
    println!("{}", sum_lines(input));
}
