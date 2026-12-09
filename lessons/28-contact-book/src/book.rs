//! Contact data model and in-memory `ContactBook` storage (`src/book.rs`).

use std::collections::HashMap;

#[derive(Debug)]
pub struct Contact {
    name: String,
    phone: String,
    email: String,
}

impl Contact {
    pub fn new(name: String, phone: String, email: String) -> Result<Self, String> {
        let name = name.trim().to_string();
        let phone = phone.trim().to_string();
        let email = email.trim().to_string();

        if name.is_empty() {
            return Err(String::from("contact name cannot be empty"));
        }
        if phone.is_empty() {
            return Err(String::from("phone number cannot be empty"));
        }
        if email.is_empty() || !email.contains('@') {
            return Err(String::from("email must contain '@'"));
        }
        Ok(Self { name, phone, email })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn phone(&self) -> &str {
        &self.phone
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn format_line(&self) -> String {
        format!("{} | {} | {}", self.name, self.phone, self.email)
    }
}

// `ContactBook` stores contacts keyed by their lowercased name so lookups are
// case-insensitive while preserving the original display capitalization.
#[derive(Debug)]
pub struct ContactBook {
    entries: HashMap<String, Contact>,
}

fn normalize_key(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

impl ContactBook {
    pub fn empty() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn add(&mut self, contact: Contact) -> Result<(), String> {
        let key = normalize_key(contact.name());
        if self.entries.contains_key(&key) {
            return Err(format!("contact '{}' already exists", contact.name()));
        }
        self.entries.insert(key, contact);
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&Contact> {
        let key = normalize_key(name);
        self.entries.get(&key)
    }

    pub fn edit(&mut self, name: &str, phone: String, email: String) -> Result<String, String> {
        let key = normalize_key(name);
        let Some(existing) = self.entries.get_mut(&key) else {
            return Err(format!("contact '{}' not found", name.trim()));
        };
        let validated = Contact::new(existing.name.clone(), phone, email)?;
        let display_name = validated.name.clone();
        *existing = validated;
        Ok(display_name)
    }

    pub fn delete(&mut self, name: &str) -> Result<Contact, String> {
        let key = normalize_key(name);
        let Some(removed) = self.entries.remove(&key) else {
            return Err(format!("contact '{}' not found", name.trim()));
        };
        Ok(removed)
    }

    // Returns borrowed `&Contact` references sorted alphabetically by normalized
    // key so listing is deterministic despite `HashMap`'s randomized order.
    pub fn list_sorted(&self) -> Vec<&Contact> {
        let mut keys: Vec<&str> = Vec::new();
        for key in self.entries.keys() {
            keys.push(key.as_str());
        }
        keys.sort();

        let mut sorted = Vec::new();
        for key in keys {
            if let Some(contact) = self.entries.get(key) {
                sorted.push(contact);
            }
        }
        sorted
    }
}

#[cfg(test)]
mod tests {
    use super::{Contact, ContactBook};

    #[test]
    fn validates_contact_fields() {
        assert!(Contact::new(String::from(""), String::from("123"), String::from("a@b")).is_err());
        assert!(Contact::new(String::from("Ada"), String::from(""), String::from("a@b")).is_err());
        assert!(
            Contact::new(
                String::from("Ada"),
                String::from("123"),
                String::from("no-at")
            )
            .is_err()
        );
    }

    #[test]
    fn add_find_edit_delete_and_sort_work_case_insensitively() {
        let mut book = ContactBook::empty();
        let zoe = Contact::new(
            String::from("Zoe"),
            String::from("555-0002"),
            String::from("zoe@example.com"),
        )
        .expect("valid zoe");
        let ada = Contact::new(
            String::from("Ada"),
            String::from("555-0001"),
            String::from("ada@example.com"),
        )
        .expect("valid ada");

        book.add(zoe).expect("add zoe");
        book.add(ada).expect("add ada");

        // Duplicate (different case) must fail.
        let dup = Contact::new(
            String::from("ada"),
            String::from("555-9999"),
            String::from("dup@example.com"),
        )
        .expect("valid dup");
        assert!(book.add(dup).is_err());

        // Sorted listing puts Ada before Zoe.
        let listed = book.list_sorted();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].name(), "Ada");
        assert_eq!(listed[1].name(), "Zoe");

        // Edit preserves display capitalization and updates fields.
        book.edit("ADA", String::from("555-1111"), String::from("ada@new.org"))
            .expect("edit ada");
        let found = book.find("ada").expect("ada exists");
        assert_eq!(found.phone(), "555-1111");
        assert_eq!(found.email(), "ada@new.org");

        // Delete removes the entry cleanly.
        let removed = book.delete("zoe").expect("delete zoe");
        assert_eq!(removed.name(), "Zoe");
        assert!(book.find("zoe").is_none());
    }
}
