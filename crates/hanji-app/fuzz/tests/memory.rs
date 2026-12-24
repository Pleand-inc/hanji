#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::{self, Command};

use hanji_app_fuzz::evaluate::evaluate_a_program;
use hanji_app_fuzz::freed_memory;

const TIMES: usize = 20;
const LIMIT_OF_A_RUN_IN_KIBIBYTES: usize = 512 * 1_024;

fn kibibytes_of_this_process() -> usize {
    let told = Command::new("ps")
        .args(["-o", "rss=", "-p", &process::id().to_string()])
        .output()
        .unwrap();
    let number = String::from_utf8(told.stdout).unwrap();
    number.trim().parse().unwrap()
}

#[test]
fn what_earlier_programs_freed_does_not_count_against_the_limit_of_a_run() {
    freed_memory::start_again_without_keeping_it().unwrap();
    let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds/evaluate/that-keeps-much");
    let bytes = fs::read(seed).unwrap();
    for _time in 0..TIMES {
        evaluate_a_program(&bytes).unwrap();
    }
    let held = kibibytes_of_this_process();
    assert!(held < LIMIT_OF_A_RUN_IN_KIBIBYTES, "{held} KiB");
}
