use std::mem::discriminant;
use std::num::NonZeroU16;

use crate::extent::Extent;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    TheMouse { is_here: bool },
    AMenu { is_open: bool },
    TheKeyboard { is_here: bool },
    TheDotsOfAnInch(NonZeroU16),
    ThePicture(Option<Extent>),
    ADrag { goes_on: bool },
}

pub struct FollowedState {
    parts: [Part; 6],
}

impl FollowedState {
    #[must_use]
    pub fn of_a_new_window(dots_of_an_inch: NonZeroU16) -> Self {
        Self {
            parts: [
                Part::TheMouse { is_here: false },
                Part::AMenu { is_open: false },
                Part::TheKeyboard { is_here: false },
                Part::TheDotsOfAnInch(dots_of_an_inch),
                Part::ThePicture(None),
                Part::ADrag { goes_on: false },
            ],
        }
    }

    pub fn take_the_first_change_in(&mut self, now: [Part; 6]) -> Option<Part> {
        let changed = now.into_iter().find(|part| !self.parts.contains(part))?;
        self.parts = self.parts.map(|part| {
            if discriminant(&part) == discriminant(&changed) {
                changed
            } else {
                part
            }
        });
        Some(changed)
    }
}
