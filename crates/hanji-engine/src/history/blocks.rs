use std::collections::{TryReserveError, VecDeque};

use crate::cell::Cell;

pub const BYTES_OF_A_BLOCK: usize = 65_536;
const BLOCKS_RESERVED_AT_ONCE: usize = 64;

pub fn distance(from: u32, to: u32) -> usize {
    usize::try_from(to.wrapping_sub(from)).unwrap_or(usize::MAX)
}

#[derive(Debug, Default)]
pub struct Blocks {
    held: VecDeque<Vec<u8>>,
    first: u32,
    end: u32,
}

impl Blocks {
    pub fn end(&self) -> u32 {
        self.end
    }

    pub fn bytes_reserved(&self) -> usize {
        self.held.len() * BYTES_OF_A_BLOCK + self.held.capacity() * size_of::<Vec<u8>>()
    }

    pub fn room(&self) -> usize {
        (self.held.len() * BYTES_OF_A_BLOCK).saturating_sub(distance(self.first, self.end))
    }

    pub fn count(&self) -> usize {
        self.held.len()
    }

    pub fn has_places(&self) -> bool {
        self.held.capacity() > 0
    }

    pub fn bytes_before(&self, place: u32) -> usize {
        distance(self.first, place)
    }

    pub fn reserve_places(&mut self) -> Result<(), TryReserveError> {
        self.held.try_reserve_exact(BLOCKS_RESERVED_AT_ONCE)
    }

    pub fn close_the_gap_before(&mut self, place: u32, fewest: usize) -> bool {
        let gap = self.bytes_before(place);
        let is_the_only_one = self.count() == 1;
        let Some(block) = self
            .held
            .front_mut()
            .filter(|block| is_the_only_one && fewest <= gap && gap <= block.len())
        else {
            return false;
        };
        drop(block.drain(..gap));
        self.first = place;
        true
    }

    pub fn add_a_block(&mut self) -> Result<(), TryReserveError> {
        if self.held.len() == self.held.capacity() {
            self.reserve_places()?;
        }
        let mut block = Vec::new();
        block.try_reserve_exact(BYTES_OF_A_BLOCK)?;
        self.held.push_back(block);
        Ok(())
    }

    pub fn push(&mut self, byte: u8) -> bool {
        let block = distance(self.first, self.end) / BYTES_OF_A_BLOCK;
        let Some(block) = self.held.get_mut(block) else {
            return false;
        };
        block.push(byte);
        self.end = self.end.wrapping_add(1);
        true
    }

    pub fn push_as_often_as_it_fits(&mut self, bytes: &[u8], most: usize) -> usize {
        let count = self
            .room_in_the_block_with_the_end()
            .checked_div(bytes.len())
            .map_or(0, |count| count.min(most));
        if count > 0
            && let Some(block) = self.block_with_the_end()
        {
            let start = block.len();
            let end = start + count * bytes.len();
            block.extend(bytes.iter().copied());
            while block.len() < end {
                let written = block.len() - start;
                block.extend_from_within(start..start + written.min(end - block.len()));
            }
        }
        self.end_after(count * bytes.len());
        count
    }

    pub fn push_the_letters_that_fit(&mut self, letters: &[Cell]) -> usize {
        let fitting = letters
            .get(..self.room_in_the_block_with_the_end())
            .unwrap_or(letters);
        if let Some(block) = self.block_with_the_end() {
            block.extend(
                fitting
                    .iter()
                    .map(|cell| cell.lowest_byte_of_the_character()),
            );
        }
        self.end_after(fitting.len());
        fitting.len()
    }

    fn room_in_the_block_with_the_end(&self) -> usize {
        let written_into_it = distance(self.first, self.end) % BYTES_OF_A_BLOCK;
        self.room().min(BYTES_OF_A_BLOCK - written_into_it)
    }

    fn block_with_the_end(&mut self) -> Option<&mut Vec<u8>> {
        let written = distance(self.first, self.end);
        self.held.get_mut(written / BYTES_OF_A_BLOCK)
    }

    fn end_after(&mut self, bytes: usize) {
        self.end = self
            .end
            .wrapping_add(u32::try_from(bytes).unwrap_or(u32::MAX));
    }

    pub fn drop_before(&mut self, place: u32) {
        while distance(self.first, place) >= BYTES_OF_A_BLOCK
            && let Some(block) = self.held.pop_front()
        {
            let bytes = u32::try_from(block.len()).unwrap_or(u32::MAX);
            self.first = self.first.wrapping_add(bytes);
        }
    }

    pub fn cut_at(&mut self, place: u32) {
        let mut kept = distance(self.first, place);
        for block in &mut self.held {
            block.truncate(kept);
            kept = kept.saturating_sub(BYTES_OF_A_BLOCK);
        }
        self.end = place;
    }

    pub fn write_over(&mut self, place: u32, byte: u8) {
        let offset = distance(self.first, place);
        let held = self
            .held
            .get_mut(offset / BYTES_OF_A_BLOCK)
            .and_then(|block| block.get_mut(offset % BYTES_OF_A_BLOCK));
        if let Some(held) = held {
            *held = byte;
        }
    }

    pub fn clear(&mut self) {
        self.held = VecDeque::new();
        self.first = self.end;
    }

    pub fn bytes_between(&self, from: u32, to: u32) -> impl Iterator<Item = u8> {
        let before = distance(self.first, from);
        self.held
            .iter()
            .skip(before / BYTES_OF_A_BLOCK)
            .flatten()
            .copied()
            .skip(before % BYTES_OF_A_BLOCK)
            .take(distance(from, to))
    }

    pub fn zeros_at_the_end_of(&self, from: u32, to: u32) -> usize {
        (distance(self.first, from)..distance(self.first, to))
            .rev()
            .take_while(|offset| self.byte_at(*offset) == Some(0))
            .count()
    }

    pub fn last_byte_that_is_not_zero(&self, from: u32, to: u32) -> Option<u8> {
        (distance(self.first, from)..distance(self.first, to))
            .rev()
            .filter_map(|offset| self.byte_at(offset))
            .find(|byte| *byte != 0)
    }

    fn byte_at(&self, offset: usize) -> Option<u8> {
        self.held
            .get(offset / BYTES_OF_A_BLOCK)?
            .get(offset % BYTES_OF_A_BLOCK)
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{BYTES_OF_A_BLOCK, Blocks, distance};
    use crate::cell::Cell;
    use crate::look_table::LookNumber;

    fn blocks_that_hold(count: usize) -> Blocks {
        let mut blocks = Blocks::default();
        for number in 0..count {
            if blocks.room() == 0 {
                blocks.add_a_block().unwrap();
            }
            assert!(blocks.push(u8::try_from(number % 251).unwrap()));
        }
        blocks
    }

    fn place(offset: usize) -> u32 {
        u32::try_from(offset).unwrap()
    }

    #[test]
    fn a_byte_without_a_block_for_it_is_not_taken() {
        let mut blocks = Blocks::default();
        assert!(!blocks.push(1));
        blocks.add_a_block().unwrap();
        assert!(blocks.push(1));
        assert_eq!(blocks.room(), BYTES_OF_A_BLOCK - 1);
    }

    #[test]
    fn several_bytes_end_at_the_edge_of_their_block_though_the_next_one_has_room() {
        let mut blocks = blocks_that_hold(BYTES_OF_A_BLOCK - 7);
        blocks.add_a_block().unwrap();
        assert_eq!(blocks.push_as_often_as_it_fits(b"abc", 1), 1);
        assert_eq!(blocks.push_as_often_as_it_fits(b"abc", 5), 1);
        assert_eq!(blocks.push_as_often_as_it_fits(b"abc", 5), 0);
        let letters = [Cell::of_a_letter(b'x', LookNumber::DEFAULT); 3];
        assert_eq!(blocks.push_the_letters_that_fit(&letters), 1);
        assert_eq!(blocks.push_the_letters_that_fit(&letters), 3);
        let from = BYTES_OF_A_BLOCK - 7;
        let read: Vec<u8> = blocks
            .bytes_between(place(from), place(from + 10))
            .collect();
        assert_eq!(read, b"abcabcxxxx");
    }

    #[test]
    fn bytes_are_pushed_as_often_as_was_asked() {
        for count in 0..10 {
            let mut blocks = blocks_that_hold(5);
            assert_eq!(
                blocks.push_as_often_as_it_fits("─".as_bytes(), count),
                count
            );
            let read: Vec<u8> = blocks.bytes_between(place(5), blocks.end()).collect();
            assert_eq!(read, "─".repeat(count).as_bytes());
        }
    }

    #[test]
    fn several_bytes_without_a_block_for_them_are_not_taken() {
        let mut blocks = Blocks::default();
        let letter = Cell::of_a_letter(b'x', LookNumber::DEFAULT);
        assert_eq!(blocks.push_as_often_as_it_fits(b"abc", 1), 0);
        assert_eq!(blocks.push_the_letters_that_fit(&[letter]), 0);
        assert_eq!(blocks.end(), 0);
    }

    #[test]
    fn bytes_are_read_across_the_edge_of_a_block() {
        let blocks = blocks_that_hold(BYTES_OF_A_BLOCK + 10);
        let from = BYTES_OF_A_BLOCK - 3;
        let expected: Vec<u8> = (from..from + 6)
            .map(|number| u8::try_from(number % 251).unwrap())
            .collect();
        let read: Vec<u8> = blocks.bytes_between(place(from), place(from + 6)).collect();
        assert_eq!(read, expected);
    }

    #[test]
    fn a_block_is_given_back_when_nothing_of_it_is_needed() {
        let mut blocks = blocks_that_hold(2 * BYTES_OF_A_BLOCK + 10);
        let three_blocks = blocks.bytes_reserved();
        blocks.drop_before(place(BYTES_OF_A_BLOCK - 1));
        assert_eq!(blocks.bytes_reserved(), three_blocks);
        blocks.drop_before(place(BYTES_OF_A_BLOCK));
        assert_eq!(blocks.bytes_reserved(), three_blocks - BYTES_OF_A_BLOCK);
        let from = place(2 * BYTES_OF_A_BLOCK);
        let read: Vec<u8> = blocks.bytes_between(from, blocks.end()).collect();
        assert_eq!(read.len(), 10);
        assert_eq!(
            read.first().copied(),
            u8::try_from(2 * BYTES_OF_A_BLOCK % 251).ok()
        );
    }

    #[test]
    fn a_gap_of_the_only_block_is_closed_and_leaves_room_at_the_end() {
        let mut blocks = blocks_that_hold(BYTES_OF_A_BLOCK);
        assert!(!blocks.close_the_gap_before(place(9), 10));
        assert!(blocks.close_the_gap_before(place(10), 10));
        assert_eq!(blocks.room(), 10);
        assert!(blocks.push(7));
        let read: Vec<u8> = blocks.bytes_between(place(10), place(13)).collect();
        assert_eq!(read, [10, 11, 12]);
        let last: Vec<u8> = blocks
            .bytes_between(place(BYTES_OF_A_BLOCK), blocks.end())
            .collect();
        assert_eq!(last, [7]);
    }

    #[test]
    fn a_gap_before_two_blocks_is_not_closed() {
        let mut blocks = blocks_that_hold(BYTES_OF_A_BLOCK + 1);
        assert!(!blocks.close_the_gap_before(place(10), 1));
    }

    #[test]
    fn bytes_that_are_cut_off_are_written_again_in_their_place() {
        let mut blocks = blocks_that_hold(BYTES_OF_A_BLOCK + 10);
        let cut = place(BYTES_OF_A_BLOCK - 2);
        blocks.cut_at(cut);
        for byte in [1, 2, 3] {
            assert!(blocks.push(byte));
        }
        let read: Vec<u8> = blocks.bytes_between(cut, blocks.end()).collect();
        assert_eq!(read, [1, 2, 3]);
    }

    #[test]
    fn a_byte_is_written_over_in_the_block_that_holds_its_place() {
        let mut blocks = blocks_that_hold(2 * BYTES_OF_A_BLOCK + 10);
        blocks.drop_before(place(BYTES_OF_A_BLOCK));
        let from = 2 * BYTES_OF_A_BLOCK - 1;
        blocks.write_over(place(from + 1), 255);
        let read: Vec<u8> = blocks.bytes_between(place(from), place(from + 3)).collect();
        let neighbor = |offset: usize| u8::try_from(offset % 251).unwrap();
        assert_eq!(read, [neighbor(from), 255, neighbor(from + 2)]);
    }

    #[test]
    fn zeros_are_counted_from_the_end_back_to_the_beginning_of_the_range() {
        let mut blocks = Blocks::default();
        blocks.add_a_block().unwrap();
        for byte in [0, 0, 7, 0, 0, 0] {
            blocks.push(byte);
        }
        assert_eq!(blocks.zeros_at_the_end_of(0, 6), 3);
        assert_eq!(blocks.zeros_at_the_end_of(4, 6), 2);
        assert_eq!(blocks.zeros_at_the_end_of(0, 2), 2);
        assert_eq!(blocks.last_byte_that_is_not_zero(0, 6), Some(7));
        assert_eq!(blocks.last_byte_that_is_not_zero(0, 2), None);
    }

    #[test]
    fn a_distance_is_right_where_the_places_begin_again_from_0() {
        assert_eq!(distance(u32::MAX, 4), 5);
    }
}
