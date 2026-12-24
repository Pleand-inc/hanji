const STEP_OF_THE_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const FIRST_FACTOR: u64 = 0xBF58_476D_1CE4_E5B9;
const SECOND_FACTOR: u64 = 0x94D0_49BB_1331_11EB;

#[must_use]
pub fn bytes_of_the_seed(seed: u64, count: usize) -> Vec<u8> {
    let mut state = seed;
    let mut bytes = Vec::with_capacity(count);
    while bytes.len() < count {
        state = state.wrapping_add(STEP_OF_THE_SEED);
        bytes.extend(mixed(state).to_le_bytes());
    }
    bytes.truncate(count);
    bytes
}

fn mixed(state: u64) -> u64 {
    let first = (state ^ (state >> 30)).wrapping_mul(FIRST_FACTOR);
    let second = (first ^ (first >> 27)).wrapping_mul(SECOND_FACTOR);
    second ^ (second >> 31)
}

#[derive(Debug)]
pub struct Draws {
    bytes: Vec<u8>,
    next: usize,
}

impl Draws {
    #[must_use]
    pub fn from(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.to_vec(),
            next: 0,
        }
    }

    #[must_use]
    pub fn are_spent(&self) -> bool {
        self.next >= self.bytes.len()
    }

    pub fn below(&mut self, limit: u8) -> u8 {
        let byte = self.bytes.get(self.next).copied().unwrap_or(0);
        self.next = self.next.saturating_add(1);
        byte.checked_rem(limit).unwrap_or(0)
    }

    pub fn one_of<Item: Copy + Default>(&mut self, items: &[Item]) -> Item {
        let limit = u8::try_from(items.len()).unwrap_or(u8::MAX);
        let place = usize::from(self.below(limit));
        items.get(place).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::{Draws, bytes_of_the_seed};

    #[test]
    fn a_seed_gives_the_same_bytes_each_time_and_another_seed_gives_others() {
        assert_eq!(bytes_of_the_seed(1, 20), bytes_of_the_seed(1, 20));
        assert_ne!(bytes_of_the_seed(1, 20), bytes_of_the_seed(2, 20));
        assert_eq!(bytes_of_the_seed(1, 20).len(), 20);
    }

    #[test]
    fn a_draw_is_below_its_limit_and_takes_one_byte() {
        let mut draws = Draws::from(&[7, 200]);
        assert_eq!(draws.below(5), 2);
        assert_eq!(draws.one_of(&["a", "b", "c"]), "c");
        assert!(draws.are_spent());
        assert_eq!(draws.below(5), 0);
        assert_eq!(draws.below(0), 0);
    }
}
