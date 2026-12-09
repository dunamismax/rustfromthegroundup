//! # Exercise 3: Fix Missing Lifetime Parameter on a Struct (`E0106`)
//!
//! This starter fails to compile with error `E0106` because `Quote` holds two
//! `&str` references without declaring a lifetime parameter `<'a>`. Run
//! `cargo check -p x35-3-e0106-fix-struct-lifetime`, read the error, and add
//! `<'a>` to `Quote<'a>` and `impl<'a> Quote<'a>` so it compiles cleanly.

pub struct Quote {
    pub author: &str,
    pub text: &str,
}

impl Quote {
    pub fn format_line(&self) -> String {
        format!("\"{}\" -- {}", self.text, self.author)
    }
}
