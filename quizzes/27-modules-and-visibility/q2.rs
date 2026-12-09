mod store {
    pub struct Vault {
        secret: i32,
    }

    impl Vault {
        pub fn new(secret: i32) -> Self {
            Self { secret }
        }
    }
}

fn main() {
    let v = store::Vault::new(99);
    println!("{}", v.secret);
}
