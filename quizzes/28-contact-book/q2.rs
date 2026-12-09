use std::collections::HashMap;

struct Contact {
    phone: String,
}

fn main() {
    let mut contacts = HashMap::new();
    contacts.insert(
        String::from("ada"),
        Contact {
            phone: String::from("555-0101"),
        },
    );

    if let Some(c) = contacts.get_mut("ada") {
        c.phone = String::from("555-9999");
        println!("updated to {}", c.phone);
    } else {
        println!("not found");
    }
}
