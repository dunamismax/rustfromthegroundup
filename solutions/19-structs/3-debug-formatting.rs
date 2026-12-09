//! # Exercise 3: Compact and Pretty `Debug` Output
//!
//! Using the `#[derive(Debug)]` `SensorReading` struct below, implement two
//! functions:
//! - `format_compact(reading: &SensorReading) -> String`: return the compact
//!   single-line debug representation (`{:?}`).
//! - `format_pretty(reading: &SensorReading) -> String`: return the
//!   multi-line pretty-printed debug representation (`{:#?}`).

#[derive(Debug)]
pub struct SensorReading {
    pub label: String,
    pub celsius: i32,
}

pub fn format_compact(reading: &SensorReading) -> String {
    // `{:?}` uses the `Debug` output derived on `SensorReading`.
    format!("{reading:?}")
}

pub fn format_pretty(reading: &SensorReading) -> String {
    // `{:#?}` adds indentation and newlines for readability.
    format!("{reading:#?}")
}
