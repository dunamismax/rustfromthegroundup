struct Record {
    _title: String,
    _bytes: u64,
}

fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    assert_send_sync::<Record>();
    println!("Record is Send + Sync");
}
