#![no_main]

use hanji_app_fuzz::{evaluate, freed_memory};
use libfuzzer_sys::fuzz_target;

fuzz_target!(
    init: {
        if let Err(fault) = freed_memory::start_again_without_keeping_it() {
            panic!("{fault}");
        }
    },
    |bytes: &[u8]| {
        if let Err(fault) = evaluate::evaluate_a_program(bytes) {
            panic!("{fault}");
        }
    }
);
