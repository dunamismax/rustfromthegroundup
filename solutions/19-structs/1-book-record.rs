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
    // Parameter names match the struct fields, so field init shorthand works.
    Book {
        title,
        author,
        pages,
    }
}

pub fn book_summary(book: &Book) -> String {
    format!("{} by {} ({} pages)", book.title, book.author, book.pages)
}
