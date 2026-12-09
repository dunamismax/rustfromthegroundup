//! # Exercise 1: Newline-Framed Async Line Processor
//!
//! Write `pub async fn prefix_non_empty_lines<R, W>(mut reader: R, mut writer: W, prefix: &str) -> std::io::Result<usize>`
//! where `R: AsyncBufRead + Unpin` and `W: AsyncWrite + Unpin`:
//! - Read lines with `read_line` until EOF (`Ok(0)`).
//! - Trim trailing `\r` and `\n` from each line; skip lines that are empty
//!   after trimming whitespace.
//! - Write `"{prefix}{trimmed}\n"` to `writer` for each kept line, flush once
//!   at the end, and return the count of lines written.

use std::io;
use tokio::io::{AsyncBufRead, AsyncWrite};

pub async fn prefix_non_empty_lines<R, W>(
    mut reader: R,
    mut writer: W,
    prefix: &str,
) -> io::Result<usize>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let _ = (&mut reader, &mut writer, prefix);
    todo!()
}
