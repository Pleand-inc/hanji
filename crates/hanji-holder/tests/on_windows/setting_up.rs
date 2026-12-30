#![cfg(test)]

use std::io::{Read, Write};
use std::time::Duration;

use hanji_holder::trusting::keys_in;
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::trust::{AnswerToSettingUp, FromApp, SetUp, ToApp};

use crate::way::Way;
use crate::world::World;

const LONGEST_WAIT: Duration = Duration::from_secs(60);
const BYTES_READ_AT_ONCE: usize = 4_096;

fn answer_to_setting_up_over(mut pipe: Way) -> AnswerToSettingUp {
    let asks = FromApp::SetUp(SetUp {
        gives_up_its_groups: false,
    });
    pipe.write_all(&asks.to_bytes().unwrap()).unwrap();
    let mut came = Vec::new();
    let mut bytes = [0; BYTES_READ_AT_ONCE];
    loop {
        while let Some((message, rest)) = message_at_the_start(&came).unwrap() {
            if let ToApp::AnswerToSettingUp(answer) = ToApp::read(message).unwrap() {
                return answer;
            }
            came = rest.to_vec();
        }
        let count = pipe.read(&mut bytes).unwrap();
        assert!(count > 0, "the holder closed the pipe without an answer");
        came.extend(&bytes[..count]);
    }
}

#[test]
fn a_holder_without_the_program_of_the_keys_makes_no_keys_and_serves_its_window() {
    let world = World::whose_holder_stands_with(("no-keys", &[]));
    let mut viewer = world.viewer();
    let pipe = Way::to(&world.file_of_the_pipe_for_acts(), LONGEST_WAIT);
    assert_eq!(answer_to_setting_up_over(pipe), AnswerToSettingUp::NotMade);
    assert!(!keys_in(&world.folder).exists());
    let terminal = viewer.opens(&["cmd.exe"]);
    viewer.types(terminal, "echo still-%OS%\r");
    viewer.until_it_has_the_line(terminal, "still-Windows_NT");
}
