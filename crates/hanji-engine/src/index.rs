use std::collections::TryReserveError;
use std::mem;

const FEWEST_SLOTS: usize = 64;
const FREE: u16 = 0;

#[derive(Debug, Default)]
pub struct Index {
    slots: Vec<u16>,
    count: usize,
}

impl Index {
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn find(&self, hash: u64, is_meant: impl Fn(u16) -> bool) -> Option<u16> {
        self.slots_from(hash)
            .map_while(|slot| self.key_in(slot))
            .find(|key| is_meant(*key))
    }

    pub fn make_room_for_one(
        &mut self,
        hash_of: impl Fn(u16) -> u64,
    ) -> Result<(), TryReserveError> {
        if (self.count + 1) * 2 <= self.slots.len() {
            return Ok(());
        }
        let count = (self.slots.len() * 2).max(FEWEST_SLOTS);
        let mut slots = Vec::new();
        slots.try_reserve_exact(count)?;
        slots.resize(count, FREE);
        for key in mem::replace(&mut self.slots, slots) {
            if key != FREE {
                self.settle(hash_of(key), key);
            }
        }
        Ok(())
    }

    pub fn put(&mut self, hash: u64, key: u16) {
        self.settle(hash, key);
        self.count += 1;
    }

    pub fn remove(&mut self, key: u16, hash_of: impl Fn(u16) -> u64) {
        let Some(mut gap) = self
            .slots_from(hash_of(key))
            .take_while(|slot| self.key_in(*slot).is_some())
            .find(|slot| self.key_in(*slot) == Some(key))
        else {
            return;
        };
        self.count -= 1;
        let mut slot = gap;
        loop {
            slot = (slot + 1) & self.last_slot();
            let Some(later) = self.key_in(slot) else {
                break;
            };
            let home = self.home_of(hash_of(later));
            if self.steps_between(home, slot) >= self.steps_between(gap, slot) {
                self.fill(gap, later);
                gap = slot;
            }
        }
        self.fill(gap, FREE);
    }

    fn settle(&mut self, hash: u64, key: u16) {
        let free = self
            .slots_from(hash)
            .find(|slot| self.key_in(*slot).is_none());
        if let Some(slot) = free {
            self.fill(slot, key);
        }
    }

    fn fill(&mut self, slot: usize, key: u16) {
        if let Some(filled) = self.slots.get_mut(slot) {
            *filled = key;
        }
    }

    fn key_in(&self, slot: usize) -> Option<u16> {
        self.slots.get(slot).copied().filter(|key| *key != FREE)
    }

    fn last_slot(&self) -> usize {
        self.slots.len().saturating_sub(1)
    }

    fn home_of(&self, hash: u64) -> usize {
        let last = u64::try_from(self.last_slot()).unwrap_or(u64::MAX);
        usize::try_from(hash & last).unwrap_or(0)
    }

    fn steps_between(&self, from: usize, to: usize) -> usize {
        to.wrapping_sub(from) & self.last_slot()
    }

    fn slots_from(&self, hash: u64) -> impl Iterator<Item = usize> {
        let home = self.home_of(hash);
        let last = self.last_slot();
        (0..self.slots.len()).map(move |step| (home + step) & last)
    }
}

#[cfg(test)]
mod tests {
    use super::Index;

    const SLOTS_AT_FIRST: u64 = 64;

    fn all_at_the_last_slot(_: u16) -> u64 {
        SLOTS_AT_FIRST - 1
    }

    fn two_homes(key: u16) -> u64 {
        u64::from(key % 2)
    }

    fn holding(keys: &[u16], hash_of: fn(u16) -> u64) -> Index {
        let mut index = Index::default();
        for key in keys {
            index.make_room_for_one(hash_of).unwrap();
            index.put(hash_of(*key), *key);
        }
        index
    }

    fn holds(index: &Index, key: u16, hash_of: fn(u16) -> u64) -> bool {
        index.find(hash_of(key), |found| found == key) == Some(key)
    }

    #[test]
    fn keys_with_one_home_are_all_found_past_the_last_slot() {
        let index = holding(&[1, 2, 3], all_at_the_last_slot);
        for key in 1..=3 {
            assert!(holds(&index, key, all_at_the_last_slot), "{key}");
        }
        assert!(!holds(&index, 4, all_at_the_last_slot));
    }

    #[test]
    fn a_key_that_is_removed_leaves_the_others_where_they_are_found() {
        for removed in 1..=6 {
            let mut index = holding(&[1, 2, 3, 4, 5, 6], two_homes);
            index.remove(removed, two_homes);
            assert_eq!(index.count(), 5);
            for key in 1..=6 {
                assert_eq!(holds(&index, key, two_homes), key != removed, "{key}");
            }
        }
    }

    #[test]
    fn a_key_that_is_not_there_is_not_removed() {
        let mut index = holding(&[1], two_homes);
        index.remove(3, two_homes);
        assert_eq!(index.count(), 1);
        assert!(holds(&index, 1, two_homes));
    }

    #[test]
    fn every_key_is_found_after_the_slots_grew() {
        let keys: Vec<u16> = (1..=1_000).collect();
        let index = holding(&keys, u64::from);
        assert!(keys.iter().all(|key| holds(&index, *key, u64::from)));
    }

    #[test]
    fn an_empty_index_holds_nothing() {
        let index = Index::default();
        assert_eq!(index.find(7, |_| true), None);
    }
}
