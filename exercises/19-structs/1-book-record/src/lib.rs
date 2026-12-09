//! # Exercise 1: Build and Describe a Book Struct
//!
//! Define a `Book` struct (already declared below) and implement two functions:
//! - `create_book(title: String, author: String, pages: u32) -> Book`: build
//!   and return a `Book` using field init shorthand.
//! - `book_summary(book: &Book) -> String`: borrow `book` and return
//!   `"{title} by {author} ({pages} pages)"`.

#[derive(Debug)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
}

pub fn create_book(title: String, author: String, pages: u32) -> Book {
    let _ = (title, author, pages);
    todo!()
}

pub fn book_summary(book: &Book) -> String {
    let _ = book;
    todo!()
}
