enum Chain {
    Link(i32, Chain),
    End,
}

fn main() {
    let _c = Chain::Link(1, Chain::End);
}
