//! # Exercise 1: Eliminate Padding in a `#[repr(C)]` Struct
//!
//! `PacketHeader` uses `#[repr(C)]`, so the compiler cannot reorder its fields
//! automatically. Because its small and large fields alternate, it currently
//! occupies 32 bytes instead of 16. Reorder the five fields inside
//! `PacketHeader` (keeping `#[repr(C)]` and every field name and type intact)
//! so `std::mem::size_of::<PacketHeader>() == 16`.

/// A C-compatible header whose fields are currently poorly ordered.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub version: u8,
    pub timestamp: u64,
    pub port: u16,
    pub checksum: u32,
    pub flags: u8,
}

/// Returns the byte size of `PacketHeader`.
pub fn header_size() -> usize {
    std::mem::size_of::<PacketHeader>()
}
