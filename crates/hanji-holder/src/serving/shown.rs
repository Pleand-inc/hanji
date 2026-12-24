use std::collections::VecDeque;

use hanji_protocol::numbers::{Room, SequenceNumber, TerminalNumber};

use super::kept_engine::Mark;
use super::limits::MOST_UNTAKEN_SCREENS;
use crate::programs;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Claim {
    pub shown_from: u64,
    pub typed_at: Option<u64>,
}

impl Claim {
    pub const fn goes_before(self, other: Self) -> bool {
        match (self.typed_at, other.typed_at) {
            (Some(own), Some(others)) => own > others,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => self.shown_from < other.shown_from,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Shown {
    pub terminal: TerminalNumber,
    pub room: Room,
    pub claim: Claim,
    pub since: Option<SequenceNumber>,
    drawn: Option<Mark>,
    drawn_at: u64,
    untaken: VecDeque<SequenceNumber>,
}

pub fn room_of_a_program(room: Room) -> programs::Room {
    programs::Room {
        columns: room.size.columns,
        rows: room.size.rows,
        cell_width: room.width_of_a_cell,
        cell_height: room.height_of_a_cell,
    }
}

impl Shown {
    pub fn begin(terminal: TerminalNumber, room: Room, moment: u64) -> Self {
        Self {
            terminal,
            room,
            claim: Claim {
                shown_from: moment,
                typed_at: None,
            },
            since: None,
            drawn: None,
            drawn_at: 0,
            untaken: VecDeque::new(),
        }
    }

    pub fn is_shown_anew(&mut self, room: Room, since: Option<SequenceNumber>) {
        self.room = room;
        self.since = since;
        self.drawn = None;
    }

    pub fn is_to_be_drawn_whole(&mut self) {
        self.since = None;
        self.drawn = None;
    }

    pub fn wants(&self, present: Mark) -> bool {
        self.untaken.len() < MOST_UNTAKEN_SCREENS && self.drawn != Some(present)
    }

    pub fn was_never_drawn(&self) -> bool {
        self.drawn.is_none()
    }

    pub fn drawn_at(&self) -> u64 {
        self.drawn_at
    }

    pub fn is_drawn(&mut self, sequence: SequenceNumber, present: (Mark, u64)) {
        let (mark, moment) = present;
        self.since = Some(sequence);
        self.drawn = Some(mark);
        self.drawn_at = moment;
        self.untaken.push_back(sequence);
    }

    pub fn is_taken_up_to(&mut self, sequence: SequenceNumber) {
        if let Some(place) = self.untaken.iter().position(|sent| *sent == sequence) {
            self.untaken.drain(..=place);
        }
    }
}

#[cfg(test)]
mod tests {
    use hanji_protocol::numbers::{Room, SequenceNumber, Size, TerminalNumber};

    use super::{Claim, Shown};

    const ROOM: Room = Room {
        size: Size {
            columns: 80,
            rows: 24,
        },
        width_of_a_cell: 8,
        height_of_a_cell: 16,
    };

    fn claim(shown_from: u64, typed_at: Option<u64>) -> Claim {
        Claim {
            shown_from,
            typed_at,
        }
    }

    #[test]
    fn the_viewer_that_typed_last_decides_and_else_the_one_that_shows_longest() {
        assert!(claim(1, None).goes_before(claim(2, None)));
        assert!(claim(2, Some(3)).goes_before(claim(1, None)));
        assert!(!claim(1, None).goes_before(claim(2, Some(3))));
        assert!(claim(2, Some(5)).goes_before(claim(1, Some(4))));
    }

    #[test]
    fn a_screen_that_was_taken_takes_the_ones_before_it_along() {
        let mut shown = Shown::begin(TerminalNumber(1), ROOM, 0);
        let sent = [3, 4].map(|change| SequenceNumber { engine: 1, change });
        shown.untaken.extend(sent);
        shown.is_taken_up_to(SequenceNumber {
            engine: 2,
            change: 9,
        });
        assert_eq!(shown.untaken, sent);
        shown.is_taken_up_to(sent[1]);
        assert!(shown.untaken.is_empty());
    }
}
