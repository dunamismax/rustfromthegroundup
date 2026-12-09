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

fn pick(is_dog: bool) -> Box<dyn Speak> {
    if is_dog {
        Box::new(Dog)
    } else {
        Box::new(Cat)
    }
}

fn main() {
    println!("{} / {}", pick(true).sound(), pick(false).sound());
}
