use crate::refusal::Refusal;
use crate::state::{PartOfTheState, StateWriter, demand};

const FIRST_CONTINUATION: u8 = 0x80;
const LAST_CONTINUATION: u8 = 0xBF;
const BITS_OF_A_CONTINUATION: u8 = 0x3F;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Then {
    Pending,
    Character(char),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Read {
    pub mark_first: bool,
    pub then: Then,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Partial {
    value: u32,
    missing: u8,
    lowest: u8,
    highest: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Decoder {
    partial: Option<Partial>,
}

impl Decoder {
    pub fn read(&mut self, byte: u8) -> Read {
        match self.partial.take() {
            None => Read {
                mark_first: false,
                then: self.begin(byte),
            },
            Some(partial) if byte < partial.lowest || byte > partial.highest => Read {
                mark_first: true,
                then: self.begin(byte),
            },
            Some(partial) => Read {
                mark_first: false,
                then: self.go_on(partial, byte),
            },
        }
    }

    pub fn give_up(&mut self) -> bool {
        self.partial.take().is_some()
    }

    fn begin(&mut self, byte: u8) -> Then {
        match byte {
            0x00..=0x7F => Then::Character(char::from(byte)),
            0xC2..=0xDF => self.wait_for(1, u32::from(byte & 0x1F)),
            0xE0..=0xEF => self.wait_for(2, u32::from(byte & 0x0F)),
            0xF0..=0xF4 => self.wait_for(3, u32::from(byte & 0x07)),
            0x80..=0xC1 | 0xF5..=0xFF => Then::Character(char::REPLACEMENT_CHARACTER),
        }
    }

    fn wait_for(&mut self, missing: u8, value: u32) -> Then {
        self.partial = partial_with(missing, value);
        Then::Pending
    }

    fn go_on(&mut self, partial: Partial, byte: u8) -> Then {
        let value = (partial.value << 6) + u32::from(byte & BITS_OF_A_CONTINUATION);
        if partial.missing > 1 {
            self.wait_for(partial.missing - 1, value)
        } else {
            Then::Character(char::from_u32(value).unwrap_or(char::REPLACEMENT_CHARACTER))
        }
    }

    pub fn is_waiting(&self) -> bool {
        self.partial.is_some()
    }
}

fn partial_with(missing: u8, value: u32) -> Option<Partial> {
    let partial = Partial {
        value,
        missing,
        lowest: FIRST_CONTINUATION,
        highest: LAST_CONTINUATION,
    };
    match (missing, value) {
        (2, 0x00) => Some(Partial {
            lowest: 0xA0,
            ..partial
        }),
        (2, 0x0D) => Some(Partial {
            highest: 0x9F,
            ..partial
        }),
        (3, 0x00) => Some(Partial {
            lowest: 0x90,
            ..partial
        }),
        (3, 0x04) => Some(Partial {
            highest: 0x8F,
            ..partial
        }),
        (1, 0x02..=0x35F | 0x380..=0x43FF) | (2, 0x01..=0x10F) | (3, 0x01..=0x03) => Some(partial),
        _ => None,
    }
}

impl PartOfTheState for Decoder {
    fn write_to(&self, state: &mut StateWriter) {
        let (missing, value) = self
            .partial
            .map_or((0, 0), |partial| (partial.missing, partial.value));
        missing.write_to(state);
        value.write_to(state);
    }

    fn read_from(state: &mut &[u8]) -> Result<Self, Refusal> {
        let missing = u8::read_from(state)?;
        let value = u32::read_from(state)?;
        let partial = partial_with(missing, value);
        demand(partial.is_some() || (missing, value) == (0, 0))?;
        Ok(Self { partial })
    }
}

#[cfg(test)]
mod tests {
    use super::{Decoder, Read, Then};

    fn shown(bytes: &[u8]) -> String {
        let mut decoder = Decoder::default();
        let mut text = String::new();
        for byte in bytes {
            let read = decoder.read(*byte);
            if read.mark_first {
                text.push(char::REPLACEMENT_CHARACTER);
            }
            if let Then::Character(character) = read.then {
                text.push(character);
            }
        }
        text
    }

    #[test]
    fn each_character_of_one_to_four_bytes_is_read() {
        assert_eq!(shown("a\u{7f}é한🧑".as_bytes()), "a\u{7f}é한🧑");
    }

    #[test]
    fn the_first_and_the_last_character_of_each_length_are_read() {
        let edges = "\u{0}\u{7f}\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}";
        assert_eq!(shown(edges.as_bytes()), edges);
    }

    #[test]
    fn each_first_byte_of_a_character_of_three_and_of_four_bytes_is_read() {
        let characters = "\u{1000}\u{c000}\u{f000}\u{40000}\u{c0000}";
        assert_eq!(shown(characters.as_bytes()), characters);
    }

    #[test]
    fn a_character_waits_until_its_last_byte() {
        let mut decoder = Decoder::default();
        let waits = Read {
            mark_first: false,
            then: Then::Pending,
        };
        assert_eq!(decoder.read(0xF0), waits);
        assert_eq!(decoder.read(0x9F), waits);
        assert_eq!(decoder.read(0xA7), waits);
        assert_eq!(decoder.read(0x91).then, Then::Character('🧑'));
    }

    #[test]
    fn a_byte_that_begins_nothing_is_one_mark() {
        assert_eq!(shown(b"a\xFFb"), "a\u{fffd}b");
        assert_eq!(shown(b"\x80\xBF\xC0\xC1\xF5"), "\u{fffd}".repeat(5));
    }

    #[test]
    fn a_byte_that_is_not_allowed_after_the_first_one_is_a_mark_of_its_own() {
        assert_eq!(shown(b"\xE0\x80\x80"), "\u{fffd}".repeat(3));
        assert_eq!(shown(b"\xE0\x9F\x80"), "\u{fffd}".repeat(3));
        assert_eq!(shown(b"\xED\xA0\x80"), "\u{fffd}".repeat(3));
        assert_eq!(shown(b"\xF0\x8F\x80\x80"), "\u{fffd}".repeat(4));
        assert_eq!(shown(b"\xF4\x90\x80\x80"), "\u{fffd}".repeat(4));
    }

    #[test]
    fn a_character_that_is_cut_off_is_one_mark_and_the_next_byte_is_read_again() {
        assert_eq!(shown(b"\xED\x95a"), "\u{fffd}a");
        assert_eq!(shown(b"\xED\x95\xED\x95\x9C"), "\u{fffd}한");
        assert_eq!(shown(b"\xF0\x9F\xA7\xC0"), "\u{fffd}\u{fffd}");
        assert_eq!(shown(b"\xC3\xC3\xA9"), "\u{fffd}é");
    }

    #[test]
    fn giving_up_tells_whether_a_character_was_open_and_forgets_it() {
        let mut decoder = Decoder::default();
        assert!(!decoder.give_up());
        assert_eq!(decoder.read(0xED).then, Then::Pending);
        assert!(decoder.give_up());
        assert!(!decoder.give_up());
        assert_eq!(decoder.read(b'a').then, Then::Character('a'));
    }
}
