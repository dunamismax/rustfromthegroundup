struct Pair<A, B> {
    left: A,
    right: B,
}

impl<A, B> Pair<A, B> {
    fn mix<C, D>(self, other: Pair<C, D>) -> Pair<A, D> {
        Pair {
            left: self.left,
            right: other.right,
        }
    }
}

fn main() {
    let p1 = Pair { left: "hi", right: 10 };
    let p2 = Pair { left: 3.5, right: true };
    let mixed = p1.mix(p2);
    println!("left={} right={}", mixed.left, mixed.right);
}
