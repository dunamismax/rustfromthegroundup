enum Mode {
    On,
    Off,
}

fn main() {
    let mode = Mode::On;
    let value = match mode {
        Mode::On => 1,
        Mode::Off => "off",
    };
    println!("{value}");
}
