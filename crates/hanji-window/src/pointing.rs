use std::mem;

use hanji_configuration::pipe::told::{Button, Mouse, MousePhase};

use crate::pixel::Pixel;
use crate::presses::{DoubleClick, Press, Presses};
use crate::said::Said;
use crate::typing::Held;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Seen {
    pub pixel: Pixel,
    pub scale: f32,
    pub held: Held,
    pub milliseconds: u64,
}

#[derive(Clone, Copy, Debug)]
struct HeldButton {
    button: Button,
    clicks: u8,
}

#[derive(Debug, Default)]
pub struct Pointing {
    activates: Option<Button>,
    held: Vec<HeldButton>,
    presses: Presses,
    last: Option<Seen>,
}

const NO_BUTTON: HeldButton = HeldButton {
    button: Button::Left,
    clicks: 0,
};

impl Seen {
    fn told(self, phase: MousePhase, HeldButton { button, clicks }: HeldButton) -> Said {
        Said::Mouse(Mouse {
            phase,
            button,
            clicks,
            modifiers: self.held.told(),
            point: self.pixel.in_points(self.scale),
            milliseconds: self.milliseconds,
        })
    }
}

impl Pointing {
    #[must_use]
    pub fn holds_a_button(&self) -> bool {
        !self.held.is_empty()
    }

    pub fn await_the_press_that_activates(&mut self, button: Button) {
        self.activates = Some(button);
    }

    pub fn press(&mut self, (button, seen): (Button, Seen), longest: DoubleClick) -> Said {
        let press = Press {
            button,
            pixel: seen.pixel,
            milliseconds: seen.milliseconds,
        };
        let pressed = HeldButton {
            button,
            clicks: self.presses.count(press, longest),
        };
        self.held.retain(|held| held.button != button);
        self.held.push(pressed);
        self.last = Some(seen);
        let phase = if self.activates.take() == Some(button) {
            MousePhase::PressThatActivates
        } else {
            MousePhase::Press
        };
        seen.told(phase, pressed)
    }

    pub fn release(&mut self, button: Button, seen: Seen) -> Option<Said> {
        let place = self.held.iter().position(|held| held.button == button)?;
        Some(seen.told(MousePhase::Release, self.held.remove(place)))
    }

    pub fn move_to(&mut self, seen: Seen, is_active: bool) -> Vec<Said> {
        self.last = Some(seen);
        if self.holds_a_button() {
            return self
                .held
                .iter()
                .map(|held| seen.told(MousePhase::Drag, *held))
                .collect();
        }
        is_active
            .then(|| seen.told(MousePhase::Motion, NO_BUTTON))
            .into_iter()
            .collect()
    }

    #[must_use]
    pub fn leave(&self) -> Option<Said> {
        (!self.holds_a_button()).then_some(Said::ThePointerLeft)
    }

    pub fn lose_the_mouse(&mut self) -> Vec<Said> {
        let held = mem::take(&mut self.held);
        self.last.map_or_default(|last| {
            held.into_iter()
                .map(|held| last.told(MousePhase::Release, held))
                .collect()
        })
    }
}
