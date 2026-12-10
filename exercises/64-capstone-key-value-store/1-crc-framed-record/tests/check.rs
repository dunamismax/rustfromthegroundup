use x64_1_crc_framed_record::{crc32, decode_frame, encode_frame};

#[test]
fn crc32_matches_ieee_vector() {
    assert_eq!(crc32(b""), 0, "empty slice should have CRC-32 of 0");
    assert_eq!(
        crc32(b"123456789"),
        0xCBF4_3926,
        "IEEE 802.3 CRC-32 of \"123456789\" must equal 0xCBF4_3926"
    );
}

#[test]
fn encode_and_decode_round_trip() {
    let frame = encode_frame("author", "Ada Lovelace");
    assert_eq!(
        frame.len(),
        12 + "author".len() + "Ada Lovelace".len(),
        "frame length should be 12-byte header plus key and value bytes"
    );
    let (key, val) = decode_frame(&frame).expect("valid frame should decode");
    assert_eq!(key, "author");
    assert_eq!(val, "Ada Lovelace");
}

#[test]
fn detects_bit_flip_and_truncation_without_panicking() {
    let mut frame = encode_frame("k", "value");
    let truncated = &frame[..frame.len() - 2];
    assert!(
        decode_frame(truncated).is_err(),
        "truncated frame must return Err"
    );

    frame[13] ^= 0x01;
    assert!(
        decode_frame(&frame).is_err(),
        "single-bit flip in payload must fail CRC-32 check"
    );

    let bogus_huge = [0u8, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0];
    assert!(
        decode_frame(&bogus_huge).is_err(),
        "declared u32::MAX key length must return Err without panicking"
    );
}
