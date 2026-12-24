use std::str;

use super::Reader;
use hanji_engine_rules::State;

const BYTES_OF_A_STEP: usize = 8;
const BITS_OF_A_BYTE: u32 = 8;
const MOST_BYTES_LOOKED_AT_BEYOND_ASCII: usize = 384;
const FIRST_LETTER: u8 = b' ';
const LAST_LETTER: u8 = b'~';
const HIGHEST_BIT_OF_EACH: u64 = in_each_byte(0x80);
const FIRST_LETTER_IN_EACH: u64 = in_each_byte(FIRST_LETTER);
const STEP_FROM_THE_LAST_LETTER_TO_THE_HIGHEST_BIT: u64 = in_each_byte(0x7F - LAST_LETTER);

const fn in_each_byte(byte: u8) -> u64 {
    u64::from_le_bytes([byte; BYTES_OF_A_STEP])
}

impl Reader {
    pub(crate) fn is_between_characters(&self) -> bool {
        self.state == State::Text && !self.character.is_waiting()
    }

    pub(crate) fn pass_over(&mut self, count: usize) {
        self.bytes_since_a_string_began = self.bytes_since_a_string_began.saturating_add(count);
    }

    pub(crate) fn keep_the_letters_of_a_string(&mut self, bytes: &[u8]) -> usize {
        if self.state != State::Osc && self.state != State::Dcs {
            return 0;
        }
        let looked_at = if self.string_is_whole {
            bytes.get(..self.bytes_that_the_string_takes_as_it_is())
        } else {
            Some(bytes)
        };
        let letters = letters_at_the_start_of(looked_at.unwrap_or(bytes));
        if self.string_is_whole {
            self.string.extend_from_slice(letters);
        }
        self.pass_over(letters.len());
        letters.len()
    }

    fn bytes_that_the_string_takes_as_it_is(&self) -> usize {
        self.limit_of_the_open_string()
            .saturating_sub(self.bytes_since_a_string_began)
            .min(self.string.capacity() - self.string.len())
    }
}

pub fn letters_at_the_start_of(bytes: &[u8]) -> &[u8] {
    let count = count_up_to_the_first(bytes, highest_bits_up_to_the_first_that_is_no_letter);
    bytes.get(..count).unwrap_or_default()
}

pub fn characters_beyond_ascii_at_the_start_of(bytes: &[u8]) -> &str {
    let looked_at = bytes
        .get(..MOST_BYTES_LOOKED_AT_BEYOND_ASCII)
        .unwrap_or(bytes);
    let count = count_up_to_the_first(looked_at, |step| !step & HIGHEST_BIT_OF_EACH);
    let beyond = looked_at.get(..count).unwrap_or_default();
    str::from_utf8(beyond).unwrap_or_else(|fault| {
        beyond
            .get(..fault.valid_up_to())
            .and_then(|valid| str::from_utf8(valid).ok())
            .unwrap_or_default()
    })
}

fn count_up_to_the_first(bytes: &[u8], highest_bits_of: impl Fn(u64) -> u64) -> usize {
    let (steps, rest) = bytes.as_chunks();
    let mut passed = 0;
    for step in steps {
        let found = highest_bits_of(u64::from_le_bytes(*step));
        if found != 0 {
            return passed + place_of_the_lowest_byte_in(found);
        }
        passed += BYTES_OF_A_STEP;
    }
    let found = rest
        .iter()
        .position(|byte| highest_bits_of(in_each_byte(*byte)) != 0);
    passed + found.unwrap_or(rest.len())
}

fn place_of_the_lowest_byte_in(highest_bits: u64) -> usize {
    usize::try_from(highest_bits.trailing_zeros() / BITS_OF_A_BYTE).unwrap_or(0)
}

fn highest_bits_up_to_the_first_that_is_no_letter(step: u64) -> u64 {
    let before_the_first = step.wrapping_sub(FIRST_LETTER_IN_EACH) & !step;
    let behind_the_last = step.wrapping_add(STEP_FROM_THE_LAST_LETTER_TO_THE_HIGHEST_BIT) | step;
    (before_the_first | behind_the_last) & HIGHEST_BIT_OF_EACH
}

#[cfg(test)]
mod tests {
    use super::{
        BYTES_OF_A_STEP, MOST_BYTES_LOOKED_AT_BEYOND_ASCII,
        characters_beyond_ascii_at_the_start_of, letters_at_the_start_of,
    };
    use crate::reader::{Event, LIMIT_OF_A_CLIPBOARD, LIMIT_OF_A_STRING, Reader, Step};

    #[test]
    fn letters_are_taken_up_to_the_first_other_byte_in_each_place() {
        for place in 0..=2 * BYTES_OF_A_STEP {
            for byte in 0..=u8::MAX {
                let mut bytes = [b'~'; 2 * BYTES_OF_A_STEP + 1];
                bytes[place] = byte;
                let expected = if (b' '..=b'~').contains(&byte) {
                    bytes.len()
                } else {
                    place
                };
                assert_eq!(letters_at_the_start_of(&bytes), &bytes[..expected]);
            }
        }
    }

    #[test]
    fn a_letter_is_what_the_reader_gives_as_the_character_of_its_own_byte() {
        for byte in 0..=u8::MAX {
            let alone = Step {
                mark_first: false,
                event: Event::Character(char::from(byte)),
            };
            let is_a_letter = letters_at_the_start_of(&[byte]) == [byte];
            assert_eq!(Reader::default().step(byte) == alone, is_a_letter, "{byte}");
        }
    }

    #[test]
    fn a_control_from_the_backspace_to_the_carriage_return_is_passed_over_as_it_is_read() {
        for byte in 0x08..=0x0D {
            let mut read = Reader::default();
            let alone = Step {
                mark_first: false,
                event: Event::Control(byte),
            };
            assert_eq!(read.step(byte), alone, "{byte}");
            let mut passed_over = Reader::default();
            passed_over.pass_over(1);
            assert_eq!(passed_over, read, "{byte}");
        }
    }

    #[test]
    fn characters_beyond_ascii_end_at_a_letter_and_at_what_is_no_character() {
        for (bytes, taken) in [
            ("한é─🧑a".as_bytes(), "한é─🧑"),
            (b"a", ""),
            (b"", ""),
            (b"\x80\xC3\xA9", ""),
            (b"\xC3\xA9\xED\xA0\x80", "é"),
            (b"\xC3\xA9\xED\x95", "é"),
        ] {
            assert_eq!(characters_beyond_ascii_at_the_start_of(bytes), taken);
        }
    }

    #[test]
    fn a_character_that_begins_near_the_last_byte_looked_at_is_left_for_the_next_look() {
        let text = format!("é{}", "한".repeat(MOST_BYTES_LOOKED_AT_BEYOND_ASCII));
        let taken = characters_beyond_ascii_at_the_start_of(text.as_bytes());
        assert_eq!(taken.len(), MOST_BYTES_LOOKED_AT_BEYOND_ASCII - 1);
        assert!(text.starts_with(taken));
    }

    fn after_a_string_read_byte_by_byte(bytes: &[u8]) -> Reader {
        let mut reader = Reader::default();
        for byte in bytes {
            reader.step(*byte);
        }
        reader
    }

    fn after_a_string_read_in_runs(bytes: &[u8]) -> Reader {
        let mut reader = Reader::default();
        let mut left = bytes;
        while let Some((byte, behind)) = left.split_first() {
            let count = reader.keep_the_letters_of_a_string(left);
            left = if count == 0 {
                reader.step(*byte);
                behind
            } else {
                &left[count..]
            };
        }
        reader
    }

    #[test]
    fn a_string_is_kept_and_dropped_in_runs_as_byte_by_byte() {
        for opening in ["\x1B]2;", "\x1BP$q", "\x1B]52;c;", "\x1BX"] {
            for count in [
                0,
                1,
                63,
                64,
                LIMIT_OF_A_STRING - opening.len(),
                LIMIT_OF_A_STRING - opening.len() + 1,
                LIMIT_OF_A_CLIPBOARD - opening.len(),
                LIMIT_OF_A_CLIPBOARD - opening.len() + 1,
            ] {
                let text = format!("{opening}{}", "m".repeat(count));
                assert!(
                    after_a_string_read_in_runs(text.as_bytes())
                        == after_a_string_read_byte_by_byte(text.as_bytes()),
                    "{opening:?} {count}"
                );
            }
        }
    }

    #[test]
    fn each_byte_inside_a_string_is_read_in_a_run_as_alone() {
        for byte in 0..=u8::MAX {
            let bytes = [b"\x1B]2;ab", &[byte][..], b"cd"].concat();
            assert_eq!(
                after_a_string_read_in_runs(&bytes),
                after_a_string_read_byte_by_byte(&bytes),
                "{byte}"
            );
        }
    }

    #[test]
    fn the_reader_is_between_characters_outside_a_sequence_and_a_character() {
        assert!(Reader::default().is_between_characters());
        for begun in [
            &b"\x1B"[..],
            b"\x1B[",
            b"\x1B]2;",
            b"\x1BP",
            b"\x1BX",
            b"\xED\x95",
        ] {
            let mut reader = Reader::default();
            for byte in begun {
                reader.step(*byte);
            }
            assert!(!reader.is_between_characters(), "{begun:?}");
        }
    }
}
