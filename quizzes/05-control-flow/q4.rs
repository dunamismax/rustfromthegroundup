fn main() {
    let mut steps = 0;
    'outer: for row in 1..=3 {
        for col in 1..=3 {
            steps += 1;
            if row == 2 && col == 1 {
                break 'outer;
            }
        }
    }
    println!("{steps}");
}
