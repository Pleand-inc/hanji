#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Versions {
    pub lowest: u16,
    pub highest: u16,
}

pub const SPOKEN: Versions = Versions {
    lowest: 2,
    highest: 2,
};

impl Versions {
    #[must_use]
    pub fn highest_common_with(self, others: Self) -> Option<u16> {
        let highest = self.highest.min(others.highest);
        (highest >= self.lowest.max(others.lowest)).then_some(highest)
    }
}
