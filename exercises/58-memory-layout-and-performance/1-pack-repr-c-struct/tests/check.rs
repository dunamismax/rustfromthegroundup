use x58_1_pack_repr_c_struct::{PacketHeader, header_size};

#[test]
fn packet_header_packs_into_16_bytes() {
    let header = PacketHeader {
        version: 1,
        timestamp: 1_700_000_000,
        port: 8080,
        checksum: 0xdead_beef,
        flags: 0x0f,
    };
    assert_eq!(header.version, 1);
    assert_eq!(header.timestamp, 1_700_000_000);
    assert_eq!(header.port, 8080);
    assert_eq!(header.checksum, 0xdead_beef);
    assert_eq!(header.flags, 0x0f);

    assert_eq!(
        header_size(),
        16,
        "expected 16 bytes after ordering fields largest-to-smallest (got {} bytes)",
        header_size()
    );
}
