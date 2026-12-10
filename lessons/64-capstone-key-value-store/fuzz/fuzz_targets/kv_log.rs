#![no_main]

use l64_capstone_key_value_store::log::fuzz_log_bytes;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    fuzz_log_bytes(data);
});
