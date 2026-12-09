//! # Exercise 2: `let ... else` and `if let`
//!
//! Implement two functions:
//! - `format_email_domain(email: &str) -> String`: use `email.split_once('@')`
//!   with `let Some((user, domain)) = ... else { return String::from("invalid"); };`.
//!   Also return `"invalid"` if either `user` or `domain` is empty; otherwise
//!   return `format!("domain: {domain}")`.
//! - `greet_optional(name: Option<&str>) -> String`: use `if let` to return
//!   `format!("Hello, {n}!")` when `Some(n)` is given, or `"Hello, guest!"`
//!   when `None`.

pub fn format_email_domain(email: &str) -> String {
    let Some((user, domain)) = email.split_once('@') else {
        return String::from("invalid");
    };
    if user.is_empty() || domain.is_empty() {
        return String::from("invalid");
    }
    format!("domain: {domain}")
}

pub fn greet_optional(name: Option<&str>) -> String {
    if let Some(n) = name {
        format!("Hello, {n}!")
    } else {
        String::from("Hello, guest!")
    }
}
