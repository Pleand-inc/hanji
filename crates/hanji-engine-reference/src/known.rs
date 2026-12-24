use hanji_engine::reader::{Parameter, Sequence};

use crate::steps::{Act, Step};

const KNOWN_CONTROLS: [u8; 9] = [0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F];
const ESCAPES_WITHOUT_AN_INTERMEDIATE: &[u8] = b"78DEHMc=>";
const SETS_OF_CHARACTERS: &[u8] = b"0B";
const MOVEMENTS_AND_CHANGES: &[u8] = b"@ABCDEFGHILMPSTXZabdefr`";
const KNOWN_PLAIN_MODES: [u16; 1] = [4];
const KNOWN_PRIVATE_MODES: [u16; 19] = [
    1, 6, 7, 12, 25, 47, 66, 1000, 1002, 1003, 1004, 1006, 1007, 1047, 1048, 1049, 2004, 2026, 2027,
];
const KNOWN_COMMANDS: [&[u8]; 8] = [b"0", b"2", b"7", b"8", b"10", b"11", b"52", b"133"];
const KNOWN_SETTINGS: [&[u8]; 3] = [b"$qm", b"$q q", b"$qr"];

const PAINTS: [u16; 3] = [38, 48, 58];
const KIND_OF_A_DIRECT_COLOR: u16 = 2;
const KIND_OF_A_COLOR_OF_THE_PALETTE: u16 = 5;
const MOST_OF_A_COLOR: u16 = 255;
const LAST_STYLE_OF_THE_UNDERLINE: u16 = 5;

#[must_use]
pub fn is_named_by_the_spec(step: &Step) -> bool {
    let has_an_act = !step.acts.is_empty();
    let is_a_byte_without_meaning = step
        .bytes
        .iter()
        .all(|byte| b"\0\x7F\x18\x1A".contains(byte));
    (has_an_act || is_a_byte_without_meaning || !step.ends_in_text)
        && step.acts.iter().all(is_a_known_act)
}

fn is_a_known_act(act: &Act) -> bool {
    match act {
        Act::Character(_) | Act::StringCutOff | Act::SequenceCutOffByAByte => true,
        Act::Control(byte) => KNOWN_CONTROLS.contains(byte),
        Act::Escape(sequence, last) => is_a_known_escape(sequence, *last),
        Act::ControlSequence(sequence, last) => is_a_known_control_sequence(sequence, *last),
        Act::Osc(string) => is_a_known_osc(string),
        Act::Dcs(string) => KNOWN_SETTINGS.contains(&string.as_slice()),
        Act::IgnoredString => false,
    }
}

fn is_a_known_escape(sequence: &Sequence, last: u8) -> bool {
    match sequence.intermediates() {
        [] => ESCAPES_WITHOUT_AN_INTERMEDIATE.contains(&last),
        [b'(' | b')'] => SETS_OF_CHARACTERS.contains(&last),
        _ => false,
    }
}

fn is_a_known_osc(string: &[u8]) -> bool {
    let command = string.split(|byte| *byte == b';').next();
    command.is_some_and(|command| KNOWN_COMMANDS.contains(&command))
}

fn is_a_known_control_sequence(sequence: &Sequence, last: u8) -> bool {
    let parameters = sequence.parameters();
    if last != b'm' && parameters.iter().any(|parameter| parameter.after_a_colon) {
        return false;
    }
    match (sequence.mark(), sequence.intermediates()) {
        (None, []) => is_a_known_plain_sequence(parameters, last),
        (Some(b'?'), []) => match last {
            b'h' | b'l' => names_only(parameters, &KNOWN_PRIVATE_MODES),
            b'u' => first_of(parameters) == 0,
            _ => false,
        },
        (Some(b'>'), []) => match last {
            b'c' | b'q' => first_of(parameters) == 0,
            b'm' => first_of(parameters) == 4,
            b'u' => true,
            _ => false,
        },
        (Some(b'<' | b'='), []) => last == b'u',
        (None, [b'!']) => last == b'p',
        (None, [b' ']) => last == b'q',
        (None, [b'$']) => last == b'p' && names_only(parameters, &KNOWN_PLAIN_MODES),
        (Some(b'?'), [b'$']) => last == b'p' && names_only(parameters, &KNOWN_PRIVATE_MODES),
        _ => false,
    }
}

fn is_a_known_plain_sequence(parameters: &[Parameter], last: u8) -> bool {
    let first = first_of(parameters);
    match last {
        b'J' => first <= 3,
        b'K' => first <= 2,
        b'g' => first == 0 || first == 3,
        b'n' => first == 5 || first == 6,
        b'c' => first == 0,
        b't' => first == 18,
        b's' | b'u' => parameters.is_empty(),
        b'h' | b'l' => names_only(parameters, &KNOWN_PLAIN_MODES),
        b'm' => names_only_looks(parameters),
        _ => MOVEMENTS_AND_CHANGES.contains(&last),
    }
}

fn first_of(parameters: &[Parameter]) -> u16 {
    parameters.first().map_or(0, |parameter| parameter.value)
}

fn names_only(parameters: &[Parameter], modes: &[u16]) -> bool {
    !parameters.is_empty()
        && parameters
            .iter()
            .all(|parameter| modes.contains(&parameter.value))
}

fn names_only_looks(parameters: &[Parameter]) -> bool {
    let mut rest = parameters;
    while let Some((first, others)) = rest.split_first() {
        let parts = others
            .iter()
            .take_while(|parameter| parameter.after_a_colon)
            .count();
        let taken = if parts > 0 {
            let parts_of_it = others.get(..parts).unwrap_or_default();
            has_known_parts(first.value, parts_of_it).then_some(parts)
        } else if PAINTS.contains(&first.value) {
            values_of_a_color_in(others)
        } else {
            is_a_known_look(first.value).then_some(0)
        };
        let Some(taken) = taken else {
            return false;
        };
        rest = others.get(taken..).unwrap_or_default();
    }
    true
}

fn values_of_a_color_in(others: &[Parameter]) -> Option<usize> {
    let count = match first_of(others) {
        KIND_OF_A_DIRECT_COLOR => 4,
        KIND_OF_A_COLOR_OF_THE_PALETTE => 2,
        _ => return None,
    };
    others
        .get(1..count)?
        .iter()
        .all(|parameter| parameter.value <= MOST_OF_A_COLOR && !parameter.after_a_colon)
        .then_some(count)
}

fn has_known_parts(value: u16, parts: &[Parameter]) -> bool {
    let values = parts.get(1..).unwrap_or_default();
    let are_colors = values
        .iter()
        .all(|parameter| parameter.value <= MOST_OF_A_COLOR);
    match first_of(parts) {
        style if value == 4 => parts.len() == 1 && style <= LAST_STYLE_OF_THE_UNDERLINE,
        KIND_OF_A_COLOR_OF_THE_PALETTE => {
            PAINTS.contains(&value) && values.len() == 1 && are_colors
        }
        KIND_OF_A_DIRECT_COLOR => {
            PAINTS.contains(&value) && (values.len() == 3 || values.len() == 4) && are_colors
        }
        _ => false,
    }
}

fn is_a_known_look(value: u16) -> bool {
    matches!(
        value,
        0..=9 | 21..=25 | 27..=37 | 39..=47 | 49 | 53 | 55 | 59 | 90..=97 | 100..=107
    )
}

#[cfg(test)]
mod tests {
    use super::is_named_by_the_spec;
    use crate::steps::Divider;

    fn each_is_named(bytes: &[u8]) -> bool {
        Divider::default()
            .steps_in(bytes)
            .iter()
            .all(is_named_by_the_spec)
    }

    #[test]
    fn sequences_of_the_spec_are_known() {
        for bytes in [
            b"abc\r\n\t\x08".as_slice(),
            b"\x1B7\x1B8\x1B(0\x1B)B\x1Bc",
            b"\x1B[2J\x1B[K\x1B[3g\x1B[5;10H\x1B[s\x1B[u",
            b"\x1B[?1049;25h\x1B[4l\x1B[?7$p\x1B[!p\x1B[2 q",
            b"\x1B[1;38;5;9;48;2;1;2;3;4:3;58:2::1:2:3m\x1B[m",
            b"\x1B[>1u\x1B[<u\x1B[=5;2u\x1B[?u\x1B[>4;2m\x1B[>q\x1B[c",
            b"\x1B]2;title\x07\x1B]133;A\x1B\\\x1BP$qm\x1B\\",
            b"\x1B]2;cut\x18\x1B[3\xC3\xA9",
            b"\0\x7F\x18\x1A",
        ] {
            assert!(each_is_named(bytes), "{}", bytes.escape_ascii());
        }
    }

    #[test]
    fn sequences_that_the_engine_ignores_are_not() {
        for bytes in [
            b"\x05".as_slice(),
            b"\x1BZ",
            b"\x1B#8",
            b"\x1B(A",
            b"\x1B[5z",
            b"\x1B[4J",
            b"\x1B[3K",
            b"\x1B[1g",
            b"\x1B[21t",
            b"\x1B[1s",
            b"\x1B[20h",
            b"\x1B[?9999h",
            b"\x1B[?4m",
            b"\x1B[99m",
            b"\x1B[38;5m",
            b"\x1B[38;5;256m",
            b"\x1B[4:9m",
            b"\x1B[1:2H",
            b"\x1B]9;x\x07",
            b"\x1BPq\x1B\\",
            b"\x1B_x\x1B\\",
            b"\x1B[1?h",
        ] {
            assert!(!each_is_named(bytes), "{}", bytes.escape_ascii());
        }
    }
}
