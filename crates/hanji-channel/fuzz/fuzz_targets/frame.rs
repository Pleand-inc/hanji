#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_channel_fuzz::frame::read_a_frame(bytes) {
        panic!("{fault}");
    }
});
