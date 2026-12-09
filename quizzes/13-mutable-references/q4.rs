fn bump(value: &mut i32) {
    *value += 5;
}

fn main() {
    let mut score = 10;
    bump(&mut score);
    println!("{score}");
}
