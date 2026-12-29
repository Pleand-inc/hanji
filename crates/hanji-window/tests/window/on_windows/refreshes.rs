#![cfg(test)]

use std::sync::mpsc;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::{Answer, Told};
use hanji_window::windows::refreshes::answers_after_a_refresh;

const PICTURES: u32 = 30;
const LEAST_TIME_BETWEEN_TWO_ANSWERS: Duration = Duration::from_millis(3);

#[test]
fn each_answer_waits_for_a_refresh_of_the_screen_and_the_answers_keep_their_order() {
    let (to_the_app, told) = mpsc::channel();
    let begun = Instant::now();
    let answers = answers_after_a_refresh(to_the_app);
    for number in 0..PICTURES {
        answers.send(number).unwrap();
    }
    drop(answers);

    let mut incoming = Incoming::default();
    for message in told {
        incoming.add(&message);
    }
    let time = begun.elapsed();
    for number in 0..PICTURES {
        let message = incoming.message().unwrap().unwrap();
        let is_done = true;
        let answer = Answer { number, is_done };
        assert_eq!(Told::read(&message).unwrap(), Told::Drawn(answer));
    }
    assert!(
        time > LEAST_TIME_BETWEEN_TWO_ANSWERS * (PICTURES - 1),
        "{time:?}"
    );
}
