//! # Exercise 1: Eliminate Padding in a `#[repr(C)]` Struct
//!
//! `PacketHeader` uses `#[repr(C)]`, so the compiler cannot reorder its fields
//! automatically. Because its small and large fields alternate, it currently
//! occupies 32 bytes instead of 16. Reorder the five fields inside
//! `PacketHeader` (keeping `#[repr(C)]` and every field name and type intact)
//! so `std::mem::size_of::<PacketHeader>() == 16`.

/// Ordering fields from largest alignment (`u64`) to smallest (`u8`) packs
/// 8 + 4 + 2 + 1 + 1 = 16 bytes with zero internal or trailing padding.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub timestamp: u64,
    pub checksum: u32,
    pub port: u16,
    pub version: u8,
    pub flags: u8,
}

/// Returns the byte size of `PacketHeader`.
pub fn header_size() -> usize {
    std::mem::size_of::<PacketHeader>()
}
