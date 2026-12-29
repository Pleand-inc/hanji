#![cfg(test)]

use hanji_app::frames::Frames;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::told::Answer;

use crate::world::{TEXT, window};

fn picture_of(count: usize) -> Picture {
    Picture {
        size: window().size,
        base: TEXT.opaque(),
        items: vec![Item::EndOfTheClip; count],
    }
}

fn visible_frames() -> Frames {
    let mut frames = Frames::default();
    frames.note_whether_the_window_is_visible(true);
    frames
}

fn number_of_the_order(frames: &mut Frames, picture: Picture) -> Option<u32> {
    if let Some(Order::Draw { number, .. }) = frames.order_for(picture) {
        Some(number)
    } else {
        None
    }
}

fn answer(number: u32) -> Answer {
    Answer {
        number,
        is_done: true,
    }
}

#[test]
fn a_picture_waits_until_the_one_before_was_drawn() {
    let mut frames = visible_frames();
    assert_eq!(number_of_the_order(&mut frames, picture_of(1)), Some(1));
    assert!(!frames.takes_a_picture());
    assert_eq!(number_of_the_order(&mut frames, picture_of(2)), None);
    frames.note_what_was_drawn(answer(7));
    assert!(!frames.takes_a_picture());
    frames.note_what_was_drawn(answer(1));
    assert_eq!(number_of_the_order(&mut frames, picture_of(2)), Some(2));
}

#[test]
fn a_picture_that_shows_nothing_new_is_not_sent() {
    let mut frames = visible_frames();
    frames.order_for(picture_of(1));
    frames.note_what_was_drawn(answer(1));
    assert_eq!(number_of_the_order(&mut frames, picture_of(1)), None);
}

#[test]
fn a_hidden_window_gets_no_picture_and_a_shown_one_gets_the_same_again() {
    let mut frames = visible_frames();
    frames.order_for(picture_of(1));
    frames.note_what_was_drawn(answer(1));
    frames.note_whether_the_window_is_visible(false);
    assert_eq!(number_of_the_order(&mut frames, picture_of(2)), None);
    frames.note_whether_the_window_is_visible(true);
    assert_eq!(number_of_the_order(&mut frames, picture_of(1)), Some(2));
}
