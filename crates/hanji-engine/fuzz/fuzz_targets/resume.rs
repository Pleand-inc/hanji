#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_engine_fuzz::resume::resume_a_stream(bytes) {
        panic!("{fault}");
    }
});
