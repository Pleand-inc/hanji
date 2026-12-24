#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    #[cfg(target_os = "macos")]
    if let Err(fault) = hanji_engine_fuzz::reference::compare_a_stream(bytes) {
        panic!("{fault}");
    }
    #[cfg(not(target_os = "macos"))]
    panic!(
        "the reference is published for macOS alone, and {} bytes were given",
        bytes.len()
    );
});
