use std::fmt;

struct Version {
    major: u8,
    minor: u8,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

fn main() {
    let v = Version { major: 2, minor: 1 };
    let text = v.to_string();
    println!("{v} (len {})", text.len());
}
