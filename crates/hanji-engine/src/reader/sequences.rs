use super::{Event, Parameter, Reader, Sequence};
use hanji_engine_rules::parameter_after;

const OPENING: &[u8] = b"\x1B[";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WholeSequence {
    pub event: Event,
    pub bytes: usize,
}

impl Sequence {
    fn take_every_parameter_of(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut open = Parameter::default();
        let mut places = self.parameters.iter_mut();
        self.parameter_count = 1;
        for byte in bytes {
            if byte.is_ascii_digit() {
                open.value = parameter_after(open.value, u16::from(*byte - b'0'));
                open.given = true;
                continue;
            }
            if let Some(place) = places.next() {
                *place = open;
                self.parameter_count += 1;
            }
            open = Parameter {
                after_a_colon: *byte == b':',
                ..Parameter::default()
            };
        }
        if let Some(place) = places.next() {
            *place = open;
        }
    }
}

impl Reader {
    pub(crate) fn read_a_whole_control_sequence(&mut self, bytes: &[u8]) -> Option<WholeSequence> {
        let behind_the_opening = bytes.strip_prefix(OPENING)?;
        if !self.is_between_characters() {
            return None;
        }
        let (mark, parameters_and_the_rest) = match behind_the_opening.split_first() {
            Some((mark @ b'<'..=b'?', rest)) => (Some(*mark), rest),
            Some(_) | None => (None, behind_the_opening),
        };
        let count = parameters_and_the_rest
            .iter()
            .take_while(|byte| is_of_a_parameter(**byte))
            .count();
        let (parameters, rest) = parameters_and_the_rest.split_at_checked(count)?;
        let last = rest
            .first()
            .copied()
            .filter(|byte| ends_a_sequence(*byte))?;
        self.sequence = Sequence::default();
        self.sequence.mark = mark;
        self.sequence.take_every_parameter_of(parameters);
        let bytes = OPENING.len() + usize::from(mark.is_some()) + count + 1;
        self.pass_over(bytes);
        Some(WholeSequence {
            event: self.end_of_a_sequence(Event::ControlSequence(last)),
            bytes,
        })
    }
}

fn is_of_a_parameter(byte: u8) -> bool {
    (b'0'..=b';').contains(&byte)
}

fn ends_a_sequence(byte: u8) -> bool {
    (b'@'..=b'~').contains(&byte)
}

#[cfg(test)]
mod tests {
    use super::WholeSequence;
    use crate::reader::{Event, Reader, Step};

    fn after(bytes: &[u8]) -> (Reader, Option<Step>) {
        let mut reader = Reader::default();
        let last = bytes.iter().map(|byte| reader.step(*byte)).last();
        (reader, last)
    }

    #[test]
    fn a_sequence_is_read_at_once_as_byte_by_byte_or_not_at_all() {
        let twenty_five = ";".repeat(24);
        for begun in [
            "",
            "0",
            "38;5;200",
            "4:3",
            ";;",
            "?",
            "?2026",
            "<",
            ">1",
            "=1;2",
            "1?",
            "?1?",
            "1 ",
            "!",
            "$",
            "70000",
            "1\n",
            "\x00",
            "\x1B",
            &twenty_five,
        ] {
            for byte in 0..=u8::MAX {
                let mut bytes = format!("\x1B[{begun}").into_bytes();
                bytes.push(byte);
                let (byte_by_byte, last) = after(&bytes);
                let mut at_once = Reader::default();
                let read = at_once.read_a_whole_control_sequence(&bytes);
                if let Some(WholeSequence {
                    event,
                    bytes: count,
                }) = read
                {
                    assert_eq!(count, bytes.len(), "{begun:?} {byte}");
                    assert_eq!(last.map(|step| step.event), Some(event), "{begun:?} {byte}");
                    assert_eq!(at_once, byte_by_byte, "{begun:?} {byte}");
                } else {
                    assert_eq!(at_once, Reader::default(), "{begun:?} {byte}");
                }
            }
        }
    }

    #[test]
    fn a_sequence_of_parameters_with_and_without_a_mark_is_read_at_once() {
        for (text, last, count) in [
            ("\x1B[m", b'm', 3),
            ("\x1B[1;2H", b'H', 6),
            ("\x1B[?7lx", b'l', 5),
        ] {
            let read = Reader::default().read_a_whole_control_sequence(text.as_bytes());
            let whole = WholeSequence {
                event: Event::ControlSequence(last),
                bytes: count,
            };
            assert_eq!(read, Some(whole), "{text:?}");
        }
    }

    #[test]
    fn a_sequence_that_the_bytes_do_not_end_is_left() {
        for text in ["\x1B", "\x1B[", "\x1B[?", "\x1B[38;5"] {
            let read = Reader::default().read_a_whole_control_sequence(text.as_bytes());
            assert_eq!(read, None, "{text:?}");
        }
    }

    #[test]
    fn a_sequence_after_an_open_character_is_left_to_the_step_that_marks_it() {
        let (mut reader, _) = after(b"\xED\x95");
        assert_eq!(reader.read_a_whole_control_sequence(b"\x1B[m"), None);
    }
}
