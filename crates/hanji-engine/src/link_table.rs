mod state;

use std::collections::{TryReserveError, VecDeque};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::num::NonZeroU64;

use crate::copying::{copy_of, copy_of_bytes};
use crate::growing::Growth;
use crate::index::Index;
use hanji_engine_rules::fits;

const MOST_LINKS: usize = 4_096;
const MOST_BYTES_OF_ALL_LINKS: usize = 1_048_576;
const MOST_BYTES_OF_AN_ADDRESS: usize = 2_083;
const MOST_BYTES_OF_AN_ID: usize = 250;
const COUNT_OF_KEYS: u64 = 65_535;
const GROWTH: Growth = Growth {
    fewest: 16,
    most: MOST_LINKS,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LinkNumber(NonZeroU64);

impl LinkNumber {
    pub(crate) fn of(number: u64) -> Option<Self> {
        NonZeroU64::new(number).map(Self)
    }

    pub(crate) fn number(self) -> u64 {
        self.0.get()
    }
}

#[derive(Debug)]
struct Link {
    id: Vec<u8>,
    address: String,
}

impl Link {
    fn bytes(&self) -> usize {
        self.id.len() + self.address.len()
    }

    fn hash(&self) -> u64 {
        hash_of(&self.id, &self.address)
    }
}

#[derive(Debug, Default)]
pub struct LinkTable {
    links: VecDeque<Link>,
    keys_of_those_with_an_id: Index,
    bytes: usize,
    count_of_all_that_began: u64,
}

impl LinkTable {
    pub fn begin(
        &mut self,
        id: &[u8],
        address: &str,
    ) -> Result<Option<LinkNumber>, TryReserveError> {
        if id.len() > MOST_BYTES_OF_AN_ID || address.len() > MOST_BYTES_OF_AN_ADDRESS {
            return Ok(None);
        }
        if holds_a_control_character(id) || holds_a_control_character(address.as_bytes()) {
            return Ok(None);
        }
        if !id.is_empty()
            && let Some(number) = self.number_of(id, address)
        {
            return Ok(Some(number));
        }
        let link = Link {
            id: copy_of_bytes(id)?,
            address: copy_of(address)?,
        };
        self.make_room_for_one()?;
        while !self.has_room_for(&link) {
            self.drop_the_oldest();
        }
        Ok(Some(self.add(link)))
    }

    fn number_of(&self, id: &[u8], address: &str) -> Option<LinkNumber> {
        let last = self.count_of_all_that_began;
        self.keys_of_those_with_an_id
            .find(hash_of(id, address), |key| {
                link_with_the_key(&self.links, last, key)
                    .is_some_and(|link| link.id == id && link.address == address)
            })
            .and_then(|key| LinkNumber::of(number_with_the_key(last, key)))
    }

    fn make_room_for_one(&mut self) -> Result<(), TryReserveError> {
        let last = self.count_of_all_that_began;
        self.keys_of_those_with_an_id
            .make_room_for_one(|key| hash_of_the_link(&self.links, last, key))?;
        if self.links.len() == self.links.capacity() && self.links.len() < MOST_LINKS {
            self.links
                .try_reserve_exact(GROWTH.after(self.links.len()))?;
        }
        Ok(())
    }

    fn add(&mut self, link: Link) -> LinkNumber {
        let number = LinkNumber(NonZeroU64::MIN.saturating_add(self.count_of_all_that_began));
        self.count_of_all_that_began = number.number();
        self.bytes += link.bytes();
        if !link.id.is_empty() {
            self.keys_of_those_with_an_id
                .put(link.hash(), key_of(number.number()));
        }
        self.links.push_back(link);
        number
    }

    fn has_room_for(&self, link: &Link) -> bool {
        self.links.is_empty()
            || (self.links.len() < MOST_LINKS
                && fits(self.bytes, link.bytes(), MOST_BYTES_OF_ALL_LINKS))
    }

    fn drop_the_oldest(&mut self) {
        let last = self.count_of_all_that_began;
        if self
            .links
            .front()
            .is_some_and(|oldest| !oldest.id.is_empty())
        {
            let key = key_of(self.number_before_the_oldest() + 1);
            self.keys_of_those_with_an_id
                .remove(key, |key| hash_of_the_link(&self.links, last, key));
        }
        if let Some(oldest) = self.links.pop_front() {
            self.bytes -= oldest.bytes();
        }
    }

    fn number_before_the_oldest(&self) -> u64 {
        let count = u64::try_from(self.links.len()).unwrap_or(u64::MAX);
        self.count_of_all_that_began.saturating_sub(count)
    }

    fn link(&self, number: LinkNumber) -> Option<&Link> {
        let began_after_it = self.count_of_all_that_began.checked_sub(number.number())?;
        link_before_the_last(&self.links, began_after_it)
    }

    pub fn address_of(&self, number: LinkNumber) -> Option<&str> {
        self.link(number).map(|link| link.address.as_str())
    }

    pub fn count(&self) -> usize {
        self.links.len()
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn has_begun(&self, number: LinkNumber) -> bool {
        number.number() <= self.count_of_all_that_began
    }

    pub fn forget_all(&mut self) {
        *self = Self {
            count_of_all_that_began: self.count_of_all_that_began,
            ..Self::default()
        };
    }
}

fn holds_a_control_character(text: &[u8]) -> bool {
    text.iter().any(u8::is_ascii_control)
        || text
            .windows(2)
            .any(|pair| matches!(pair, [0xC2, 0x80..=0x9F]))
}

fn hash_of(id: &[u8], address: &str) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one((id, address))
}

fn key_of(number: u64) -> u16 {
    u16::try_from(number.saturating_sub(1) % COUNT_OF_KEYS + 1).unwrap_or(u16::MAX)
}

fn number_with_the_key(last: u64, key: u16) -> u64 {
    last.saturating_sub(steps_back_to_the_key(last, key))
}

fn steps_back_to_the_key(last: u64, key: u16) -> u64 {
    (u64::from(key_of(last)) + COUNT_OF_KEYS - u64::from(key)) % COUNT_OF_KEYS
}

fn link_before_the_last(links: &VecDeque<Link>, steps_back: u64) -> Option<&Link> {
    let place_of_the_last = links.len().checked_sub(1)?;
    let place = place_of_the_last.checked_sub(usize::try_from(steps_back).ok()?)?;
    links.get(place)
}

fn link_with_the_key(links: &VecDeque<Link>, last: u64, key: u16) -> Option<&Link> {
    link_before_the_last(links, steps_back_to_the_key(last, key))
}

fn hash_of_the_link(links: &VecDeque<Link>, last: u64, key: u16) -> u64 {
    link_with_the_key(links, last, key).map_or(0, Link::hash)
}

#[cfg(test)]
mod tests {
    use super::{COUNT_OF_KEYS, key_of, number_with_the_key};

    #[test]
    fn a_number_is_found_by_its_key_where_the_keys_begin_again() {
        for last in [1, 4_096, COUNT_OF_KEYS, COUNT_OF_KEYS + 1, 200_000] {
            for number in last.saturating_sub(4_095).max(1)..=last {
                assert_eq!(number_with_the_key(last, key_of(number)), number);
            }
        }
    }

    #[test]
    fn no_key_is_0() {
        assert_eq!(key_of(1), 1);
        assert_eq!(key_of(COUNT_OF_KEYS), u16::MAX);
        assert_eq!(key_of(COUNT_OF_KEYS + 1), 1);
    }
}
