use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Place {
    pub row: u16,
    pub column: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub first: u16,
    pub end: u16,
}

impl Span {
    #[must_use]
    pub fn count(self) -> u16 {
        self.end.saturating_sub(self.first)
    }

    #[must_use]
    pub fn holds(self, number: u16) -> bool {
        self.first <= number && number < self.end
    }

    pub(crate) fn numbers(self) -> Range<u16> {
        self.first..self.end
    }

    pub(crate) fn indexes(self) -> Range<usize> {
        usize::from(self.first)..usize::from(self.end)
    }
}
