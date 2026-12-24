#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_holder_fuzz::messages::read_messages(bytes) {
        panic!("{fault}");
    }
});
