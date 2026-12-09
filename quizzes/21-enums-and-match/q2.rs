enum Signal {
    Red,
    Yellow,
    Green,
}

fn main() {
    let signal = Signal::Green;
    let text = match signal {
        Signal::Red => "stop",
        Signal::Green => "go",
    };
    println!("{text}");
}
