#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_channel_fuzz::room::read_a_message_of_a_room(bytes) {
        panic!("{fault}");
    }
});
