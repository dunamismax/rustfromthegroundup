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
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

pub async fn prefix_non_empty_lines<R, W>(
    mut reader: R,
    mut writer: W,
    prefix: &str,
) -> io::Result<usize>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut line = String::new();
    let mut count = 0_usize;

    loop {
        line.clear();
        let bytes = reader.read_line(&mut line).await?;
        if bytes == 0 {
            break;
        }

        // Trimming whitespace removes both `\r\n` and surrounding spaces.
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let formatted = format!("{prefix}{trimmed}\n");
        writer.write_all(formatted.as_bytes()).await?;
        count += 1;
    }

    writer.flush().await?;
    Ok(count)
}
