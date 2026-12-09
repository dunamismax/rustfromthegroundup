struct User {
    name: String,
    visits: u32,
}

fn main() {
    let name = String::from("Ada");
    let mut user = User { name, visits: 1 };
    user.visits += 1;
    println!("{}: {}", user.name, user.visits);
}
