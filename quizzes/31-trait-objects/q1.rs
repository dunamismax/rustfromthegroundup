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

fn main() {
    let pets: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for pet in &pets {
        println!("{}", pet.sound());
    }
}
