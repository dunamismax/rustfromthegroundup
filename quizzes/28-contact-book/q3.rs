mod book {
    use std::collections::HashMap;

    pub struct ContactBook {
        entries: HashMap<String, String>,
    }

    impl ContactBook {
        pub fn empty() -> Self {
            Self {
                entries: HashMap::new(),
            }
        }
    }
}

fn main() {
    let cb = book::ContactBook::empty();
    println!("{}", cb.entries.len());
}
