const MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const INCREMENT: u64 = 1_442_695_040_888_963_407;

pub struct Drawing {
    state: u64,
}

impl Drawing {
    pub fn starting_at(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        usize::try_from(self.state >> 33).unwrap() % end
    }

    pub fn one_of<Item: Copy>(&mut self, items: &[Item]) -> Item {
        items[self.below(items.len())]
    }
}
