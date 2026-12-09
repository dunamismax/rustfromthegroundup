enum Action {
    Stop,
    Move(u32),
}

fn main() {
    let action = Action::Move(4);
    match &action {
        Action::Stop => println!("Stop"),
        Action::Move(steps) => println!("Move {steps} steps"),
    }
}
