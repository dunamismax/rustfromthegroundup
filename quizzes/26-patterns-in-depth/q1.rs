fn main() {
    let age = 15;
    match age {
        0..=12 => println!("child"),
        n @ 13..=19 => println!("teen: {n}"),
        other => println!("other: {other}"),
    }
}
