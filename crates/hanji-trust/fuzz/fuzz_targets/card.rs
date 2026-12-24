#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_trust_fuzz::card::read_a_card(bytes) {
        panic!("{fault}");
    }
});
