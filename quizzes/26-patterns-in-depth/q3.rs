struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 9, y: 0 };
    match p {
        Point { x: 0, y: 0 } => println!("origin"),
        Point { x, y: 0 } => println!("on x-axis at {x}"),
        Point { x, y } => println!("point ({x}, {y})"),
    }
}
