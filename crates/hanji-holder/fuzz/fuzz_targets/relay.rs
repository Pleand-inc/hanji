#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_holder_fuzz::relay::hear_the_relay(bytes) {
        panic!("{fault}");
    }
});
