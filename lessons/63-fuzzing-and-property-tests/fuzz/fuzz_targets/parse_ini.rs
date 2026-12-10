#![no_main]

use l63_fuzzing_and_property_tests::fuzz_parse_ini_bytes;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    fuzz_parse_ini_bytes(data);
});
