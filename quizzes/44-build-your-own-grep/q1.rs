fn grep_code(matches: usize, errors: usize) -> u8 {
    if errors > 0 {
        2
    } else if matches > 0 {
        0
    } else {
        1
    }
}

fn main() {
    println!(
        "{} {} {}",
        grep_code(2, 0),
        grep_code(0, 0),
        grep_code(2, 1)
    );
}
