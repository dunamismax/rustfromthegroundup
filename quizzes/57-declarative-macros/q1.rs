macro_rules! make_seven {
    () => {{
        let x = 7;
        x
    }};
}

fn main() {
    let x = 10;
    let m = make_seven!();
    println!("caller = {x}, macro = {m}");
}
