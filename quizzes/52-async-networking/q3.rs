use std::io::{self, BufRead, BufReader, Read};

struct ChunkedReader<'a> {
    chunks: &'a [&'a [u8]],
    index: usize,
}

impl Read for ChunkedReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.index >= self.chunks.len() {
            return Ok(0);
        }
        let chunk = self.chunks[self.index];
        self.index += 1;
        let n = chunk.len().min(buf.len());
        buf[..n].copy_from_slice(&chunk[..n]);
        Ok(n)
    }
}

fn main() {
    let chunks: &[&[u8]] = &[b"hel", b"lo\nwor"];
    let mut reader = BufReader::new(ChunkedReader { chunks, index: 0 });
    let mut line = String::new();
    reader.read_line(&mut line).expect("read_line");
    let frame = line.trim_end_matches(['\r', '\n']);
    println!("frame = {frame:?} ({})", frame.len());
}
