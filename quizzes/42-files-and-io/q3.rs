use std::io::{BufWriter, Write};

fn main() {
    let mut writer = BufWriter::new(Vec::<u8>::new());
    write!(writer, "hello").expect("write to Vec never fails");
    let before = writer.get_ref().len();
    writer.flush().expect("flush to Vec never fails");
    let after = writer.get_ref().len();
    println!("before={before} after={after}");
}
