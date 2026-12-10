fn main() {
    let mut handle: Option<&str> = Some("kv.log");
    let had_handle = handle.is_some();
    drop(handle.take());
    let after_take = handle.is_some();
    println!("had_handle = {had_handle}, after_take = {after_take}");
}
