struct Score {
    value: u32,
}

impl Score {
    fn new(value: u32) -> Self {
        Self { value }
    }

    fn add(&mut self, points: u32) {
        self.value += points;
    }

    fn current(&self) -> u32 {
        self.value
    }
}

fn main() {
    let mut s = Score::new(10);
    s.add(5);
    println!("score: {}", s.current());
}
