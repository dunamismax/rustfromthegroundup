use std::time::Duration;
use tokio::io::BufReader;
use tokio::time::timeout;
use x52_1_framed_line_codec::prefix_non_empty_lines;

#[tokio::test]
async fn prefixes_lf_and_crlf_lines_and_skips_blanks() {
    let input = b"first\n\r\n  second  \r\n   \nthird";
    let mut output = Vec::new();
    let count = timeout(
        Duration::from_secs(5),
        prefix_non_empty_lines(BufReader::new(&input[..]), &mut output, "ok: "),
    )
    .await
    .expect("codec should not time out")
    .expect("codec should succeed");

    assert_eq!(count, 3, "expected 3 non-empty lines to be written");
    assert_eq!(
        String::from_utf8(output).expect("valid utf-8"),
        "ok: first\nok: second\nok: third\n",
        "expected trimmed, prefixed lines ending in LF"
    );
}

#[tokio::test]
async fn empty_input_writes_nothing() {
    let input: &[u8] = b"";
    let mut output = Vec::new();
    let count = timeout(
        Duration::from_secs(5),
        prefix_non_empty_lines(BufReader::new(input), &mut output, "> "),
    )
    .await
    .expect("timeout")
    .expect("ok");
    assert_eq!(count, 0);
    assert!(output.is_empty());
}
