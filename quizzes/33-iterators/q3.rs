struct UpTo {
    current: u32,
    max: u32,
}

impl Iterator for UpTo {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.max {
            None
        } else {
            self.current += 1;
            Some(self.current)
        }
    }
}

fn main() {
    let mut parts = Vec::new();
    let counter = UpTo { current: 0, max: 3 };
    for n in counter {
        parts.push(n.to_string());
    }
    println!("{}", parts.join(" "));
}
