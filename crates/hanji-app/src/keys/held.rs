use hanji_configuration::pipe::told::{Modifier, Modifiers};

const BITS: [(Modifier, u8); 4] = [
    (Modifier::Shift, 1),
    (Modifier::Option, 2),
    (Modifier::Control, 4),
    (Modifier::CapsLock, 64),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    bits: u8,
}

impl Held {
    #[must_use]
    pub fn of(modifiers: Modifiers) -> Self {
        let held = BITS.iter().filter(|(held, _)| modifiers.hold(*held));
        Self {
            bits: held.map(|(_, bit)| bit).sum(),
        }
    }

    fn bit(modifier: Modifier) -> u8 {
        let mut known = BITS.iter();
        known
            .find(|(held, _)| *held == modifier)
            .map_or(0, |(_, bit)| *bit)
    }

    #[must_use]
    pub fn hold(self, modifier: Modifier) -> bool {
        self.bits & Self::bit(modifier) != 0
    }

    #[must_use]
    pub fn without(self, modifier: Modifier) -> Self {
        Self {
            bits: self.bits & !Self::bit(modifier),
        }
    }

    #[must_use]
    pub fn are_none(self) -> bool {
        self.bits == 0
    }

    #[must_use]
    pub fn number(self) -> u8 {
        self.bits + 1
    }
}
