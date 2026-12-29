#![cfg(test)]

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::told::{Answer, Told};
use hanji_window::windows::refreshes::answers_after_a_refresh;
use winsafe::DwmFlush;

const PICTURES: u32 = 30;

fn answers() -> (Sender<u32>, Receiver<Vec<u8>>) {
    let (to_the_app, told) = mpsc::channel();
    (answers_after_a_refresh(to_the_app), told)
}

fn next_in(told: &Receiver<Vec<u8>>) -> Told {
    let mut incoming = Incoming::default();
    incoming.add(&told.recv().unwrap());
    Told::read(&incoming.message().unwrap().unwrap()).unwrap()
}

fn drawn(number: u32) -> Told {
    let is_done = true;
    Told::Drawn(Answer { number, is_done })
}

fn time_of(each: impl Fn(u32)) -> Duration {
    let begun = Instant::now();
    (0..PICTURES).for_each(each);
    begun.elapsed()
}

#[test]
fn an_answer_comes_after_the_first_refresh_that_follows_its_picture() {
    let (answers, told) = answers();
    let of_the_refreshes = time_of(|_| DwmFlush().unwrap());

    let of_the_answers = time_of(|number| {
        answers.send(number).unwrap();
        assert_eq!(next_in(&told), drawn(number));
    });

    let about_as_long = of_the_refreshes / 2..of_the_refreshes * 2;
    assert!(
        about_as_long.contains(&of_the_answers),
        "{of_the_answers:?} for the answers and {of_the_refreshes:?} for the refreshes"
    );
}

#[test]
fn answers_for_pictures_without_a_pause_come_in_the_order_of_the_pictures() {
    let (answers, told) = answers();
    for number in 1..=3 {
        answers.send(number).unwrap();
    }
    for number in 1..=3 {
        assert_eq!(next_in(&told), drawn(number));
    }
}
