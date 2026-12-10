#[unsafe(no_mangle)]
pub extern "C" fn double_val(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("double = {}", double_val(7));
}
