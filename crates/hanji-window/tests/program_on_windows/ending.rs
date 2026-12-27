#![cfg(test)]

use std::fs;
use std::io::Read;
use std::process::Command;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::framed;
use hanji_configuration::pipe::order::Order;

use super::orders::{send, send_the_bytes};
use super::stage::{Stage, wait_until};

const MOST_TIME_TO_THE_OTHER_END: Duration = Duration::from_secs(1);
const KIND_WITHOUT_A_MEANING: u8 = 200;

fn opened(name: &str) -> Stage {
    let stage = Stage::open(name);
    stage.last_state(|state| state.is_visible);
    stage
}

fn has_ended(stage: &Stage) -> bool {
    stage.folder.join("ended").exists()
}

#[test]
fn hanji_ends_within_a_second_after_the_app_ended() {
    let mut stage = opened("app-ends");
    fs::write(stage.folder.join("end"), "").unwrap();
    assert!(wait_until(|| has_ended(&stage)));
    let end_of_the_app = Instant::now();
    let status = stage.hanji.wait().unwrap();
    assert!(end_of_the_app.elapsed() < MOST_TIME_TO_THE_OTHER_END);
    assert!(status.success());
}

#[test]
fn the_app_is_told_the_end_within_a_second_after_hanji_was_ended_from_outside() {
    let mut stage = opened("hanji-ends");
    stage.hanji.kill().unwrap();
    stage.hanji.wait().unwrap();
    let end_of_hanji = Instant::now();
    assert!(wait_until(|| has_ended(&stage)));
    assert!(end_of_hanji.elapsed() < MOST_TIME_TO_THE_OTHER_END);
}

#[test]
fn a_closed_window_ends_both() {
    let mut stage = opened("closes");
    let closed = Command::new("taskkill")
        .args(["/pid", &stage.hanji.id().to_string()])
        .output()
        .unwrap();
    assert!(closed.status.success());
    assert!(stage.hanji.wait().unwrap().success());
    assert!(wait_until(|| has_ended(&stage)));
}

#[test]
fn the_app_ends_the_window_by_its_order() {
    let mut stage = opened("order-to-end");
    send(&stage, &Order::End);
    assert!(stage.hanji.wait().unwrap().success());
}

#[test]
fn a_message_that_is_not_understood_ends_hanji_with_a_complaint() {
    let mut stage = opened("misreads");
    send_the_bytes(&stage, &framed(KIND_WITHOUT_A_MEANING, &[]).unwrap());
    assert!(!stage.hanji.wait().unwrap().success());
    let mut complaint = String::new();
    let mut errors = stage.hanji.stderr.take().unwrap();
    errors.read_to_string(&mut complaint).unwrap();
    assert!(complaint.contains("a message was not understood"));
}
