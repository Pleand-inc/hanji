#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Err(fault) = hanji_app_fuzz::address::find_an_address(bytes) {
        panic!("{fault}");
    }
});
