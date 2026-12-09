trait Builder {
    fn build(&self) -> Self;
}

fn run(_b: &dyn Builder) {}

fn main() {
    let _ = run;
}
