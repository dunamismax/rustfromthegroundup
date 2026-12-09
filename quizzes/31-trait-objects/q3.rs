trait Speak {
    fn sound(&self) -> &str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn sound(&self) -> &str {
        "woof"
    }
}

impl Speak for Cat {
    fn sound(&self) -> &str {
        "meow"
    }
}

fn pick(is_dog: bool) -> impl Speak {
    if is_dog { Dog } else { Cat }
}

fn main() {
    println!("{}", pick(false).sound());
}
