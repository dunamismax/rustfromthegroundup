fn main() {
    let mut next_id: u64 = 1;
    let mut ids = Vec::new();

    ids.push(next_id);
    next_id += 1;
    ids.push(next_id);
    next_id += 1;

    ids.retain(|&id| id != 2);

    ids.push(next_id);
    println!("ids = {ids:?}");
}
