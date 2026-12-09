trait Summary {
    fn headline(&self) -> String;
}

struct Draft;

fn show(item: &impl Summary) {
    println!("{}", item.headline());
}

fn main() {
    let draft = Draft;
    show(&draft);
}
