#![cfg(all(test, target_os = "macos", feature = "reference"))]

use hanji_engine_reference::speed::measure_the_speed_of_plain_text;

const ROUNDS: usize = 3;

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "the reference is built for release, so the engine is measured in a build for release"
)]
fn plain_text_takes_at_most_twice_the_time_of_the_reference_and_the_report_tells_that_alone() {
    let measured = measure_the_speed_of_plain_text().unwrap();
    assert!(measured.holds, "{}", measured.text);
    let lines: Vec<&str> = measured.text.lines().collect();
    assert_eq!(lines.len(), ROUNDS);
    for (number, line) in (1..).zip(lines) {
        let name = format!("lines of ASCII letters, round {number}: ");
        assert!(line.starts_with(&name), "{line}");
        assert!(line.ends_with("at most 2 times allowed: holds"), "{line}");
    }
}
