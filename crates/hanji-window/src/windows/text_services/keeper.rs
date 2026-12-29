use std::sync::mpsc::{Receiver, Sender};

use hanji_configuration::pipe::shape::Area;
use winsafe::{HWND, POINT};

use crate::kept_text::{KeptText, Part, Typed};
use crate::said::Said;

pub enum Change {
    Replace(Part, Vec<u16>),
    Select(Part),
    BeginAComposition,
    CompleteTheComposition,
}

pub enum Question {
    Change(Change),
    StandAt(Area),
    Units(Part, Sender<Vec<u16>>),
    Selection(Sender<Part>),
    PlaceOnTheScreen(Sender<Area>),
    TakeWhatWasTyped(Sender<Vec<Said>>),
    ForgetWhatIsFinished(Sender<Typed>),
    EndTheComposition(Sender<Typed>),
}

pub fn keep_a_text_for(window: &HWND, questions: Receiver<Question>) {
    let mut kept = KeptText::default();
    let mut place = Area::default();
    for question in questions {
        let is_heard = match question {
            Question::Change(change) => {
                make(change, &mut kept);
                window.InvalidateRect(None, false).unwrap_or_else(drop);
                true
            }
            Question::StandAt(area) => {
                place = area;
                true
            }
            Question::Units(part, answer) => answer.send(kept.units_in(part)).is_ok(),
            Question::Selection(answer) => answer.send(kept.selection()).is_ok(),
            Question::PlaceOnTheScreen(answer) => answer.send(on_the_screen(window, place)).is_ok(),
            Question::TakeWhatWasTyped(answer) => answer.send(kept.take_what_was_typed()).is_ok(),
            Question::ForgetWhatIsFinished(answer) => {
                answer.send(kept.forget_what_is_finished()).is_ok()
            }
            Question::EndTheComposition(answer) => answer.send(kept.end_the_composition()).is_ok(),
        };
        if !is_heard {
            return;
        }
    }
}

fn make(change: Change, kept: &mut KeptText) {
    match change {
        Change::Replace(part, units) => kept.replace(part, units),
        Change::Select(part) => kept.select(part),
        Change::BeginAComposition => kept.begin_a_composition(),
        Change::CompleteTheComposition => kept.complete_the_composition(),
    }
}

fn length_of(pixels: i32) -> f32 {
    i16::try_from(pixels).map_or_default(f32::from)
}

fn on_the_screen(window: &HWND, place: Area) -> Area {
    let corner = window.ClientToScreen(POINT::default()).unwrap_or_default();
    Area {
        x: length_of(corner.x) + place.x,
        y: length_of(corner.y) + place.y,
        ..place
    }
}
