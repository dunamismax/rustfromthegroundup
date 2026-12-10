fn main() {
    const HEADER_LEN: usize = 13;
    let hostile_key_len = usize::MAX;
    let frame_len = HEADER_LEN.checked_add(hostile_key_len);
    println!("frame_len = {frame_len:?}");
}
