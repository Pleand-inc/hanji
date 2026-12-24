#![cfg(test)]

use hanji_engine::reader::{Event, Parameter, Reader, Sequence};

const HAN: &[u8] = "한".as_bytes();

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn parameter_as_text(parameter: Parameter) -> String {
    let separator = if parameter.after_a_colon { ":" } else { ";" };
    if parameter.given {
        format!("{separator}{}", parameter.value)
    } else {
        separator.to_owned()
    }
}

fn parameters_as_text(sequence: &Sequence) -> String {
    let joined: String = sequence
        .parameters()
        .iter()
        .copied()
        .map(parameter_as_text)
        .collect();
    joined.chars().skip(1).collect()
}

fn sequence_as_text(sequence: &Sequence, last: u8) -> String {
    format!(
        "{}{}{}{}",
        sequence
            .mark()
            .map_or_default(|mark| char::from(mark).to_string()),
        parameters_as_text(sequence),
        text_of(sequence.intermediates()),
        char::from(last)
    )
}

fn event_as_text(event: &Event, sequence: &Sequence) -> Option<String> {
    match event {
        Event::Nothing => None,
        Event::Character(character) => Some(character.to_string()),
        Event::Control(byte) => Some(format!("^{byte:02X}")),
        Event::Escape(last) => Some(format!("ESC {}", sequence_as_text(sequence, *last))),
        Event::ControlSequence(last) => Some(format!("CSI {}", sequence_as_text(sequence, *last))),
        Event::Osc(string) => Some(format!("OSC {}", text_of(string))),
        Event::Dcs(string) => Some(format!("DCS {}", text_of(string))),
        Event::LackedMemory => Some("lacked memory".to_owned()),
    }
}

fn read(bytes: &[u8]) -> Vec<String> {
    let mut reader = Reader::default();
    let mut seen = Vec::new();
    for byte in bytes {
        let step = reader.step(*byte);
        if step.mark_first {
            seen.push("\u{fffd}".to_owned());
        }
        seen.extend(event_as_text(&step.event, reader.sequence()));
    }
    seen
}

fn string_of(opening: &[u8], bytes_from_its_opening_to_its_end: usize, end: &[u8]) -> Vec<u8> {
    let filling = bytes_from_its_opening_to_its_end - opening.len() - end.len();
    [opening, &vec![b'a'; filling], end, b"x"].concat()
}

fn count_of_strings(seen: &[String]) -> usize {
    seen.iter()
        .filter(|event| event.starts_with("OSC ") || event.starts_with("DCS "))
        .count()
}

#[test]
fn text_gives_its_characters_and_a_control_byte_is_told() {
    assert_eq!(
        read("a한\n\x07b".as_bytes()),
        ["a", "한", "^0A", "^07", "b"]
    );
}

#[test]
fn a_faulty_byte_is_one_mark() {
    assert_eq!(read(b"a\xFFb"), ["a", "\u{fffd}", "b"]);
}

#[test]
fn a_sequence_that_begins_inside_a_character_leaves_a_mark() {
    assert_eq!(
        read(&[&HAN[..2], b"\x1B[1mb"].concat()),
        ["\u{fffd}", "CSI 1m", "b"]
    );
}

#[test]
fn a_control_byte_and_a_cancel_inside_a_character_leave_a_mark() {
    assert_eq!(read(&[&HAN[..2], b"\n"].concat()), ["\u{fffd}", "^0A"]);
    assert_eq!(read(&[&HAN[..2], b"\x18"].concat()), ["\u{fffd}"]);
}

#[test]
fn nul_and_7f_inside_a_character_leave_it_whole() {
    assert_eq!(
        read(&[&HAN[..1], b"\x00", &HAN[1..2], b"\x7F", &HAN[2..]].concat()),
        ["한"]
    );
}

#[test]
fn text_that_begins_inside_a_control_sequence_is_read_and_the_sequence_is_gone() {
    assert_eq!(read(&[b"\x1B[3", HAN, b"m"].concat()), ["한", "m"]);
}

#[test]
fn a_control_sequence_gives_its_mark_its_parameters_and_its_intermediate_bytes() {
    assert_eq!(read(b"\x1B[?25h"), ["CSI ?25h"]);
    assert_eq!(read(b"\x1B[>4;2m"), ["CSI >4;2m"]);
    assert_eq!(read(b"\x1B[38:2::1:2:3m"), ["CSI 38:2::1:2:3m"]);
    assert_eq!(read(b"\x1B[?2026$p"), ["CSI ?2026$p"]);
    assert_eq!(read(b"\x1B[1 q"), ["CSI 1 q"]);
}

#[test]
fn a_parameter_that_is_left_out_is_told_from_a_zero() {
    assert_eq!(read(b"\x1B[m"), ["CSI m"]);
    assert_eq!(read(b"\x1B[0m"), ["CSI 0m"]);
    assert_eq!(read(b"\x1B[;5H"), ["CSI ;5H"]);
    assert_eq!(read(b"\x1B[5;H"), ["CSI 5;H"]);
    assert_eq!(read(b"\x1B[;H"), ["CSI ;H"]);
}

#[test]
fn a_parameter_above_65535_counts_as_65535() {
    assert_eq!(read(b"\x1B[99999999999999999999C"), ["CSI 65535C"]);
    assert_eq!(read(b"\x1B[65537C"), ["CSI 65535C"]);
    assert_eq!(read(b"\x1B[65534C"), ["CSI 65534C"]);
}

#[test]
fn a_control_sequence_takes_24_parameters_and_one_with_25_has_no_effect() {
    let with_24 = [b"\x1B[", &b"0;".repeat(23)[..], b"31mx"].concat();
    let with_25 = [b"\x1B[", &b"1;".repeat(24)[..], b"31mx"].concat();
    let with_25_and_colons = [b"\x1B[", &b"1:".repeat(24)[..], b"31mx"].concat();
    assert_eq!(
        read(&with_24),
        [format!("CSI {}31m", "0;".repeat(23)), "x".to_owned()]
    );
    assert_eq!(read(&with_25), ["x"]);
    assert_eq!(read(&with_25_and_colons), ["x"]);
    assert_eq!(
        read(&[b"\x1B[", &b";".repeat(1_000)[..], b"mx"].concat()),
        ["x"]
    );
}

#[test]
fn a_sequence_takes_2_intermediate_bytes_and_one_with_3_has_no_effect() {
    assert_eq!(read(b"\x1B[4$ mx"), ["CSI 4$ m", "x"]);
    assert_eq!(read(b"\x1B[4$$$mx"), ["x"]);
    assert_eq!(read(b"\x1B( #Bx"), ["x"]);
    assert_eq!(
        read(&[b"\x1B[", &b" ".repeat(1_000)[..], b"mx"].concat()),
        ["x"]
    );
}

#[test]
fn a_mark_that_is_not_first_takes_the_effect_of_its_sequence_away() {
    assert_eq!(read(b"\x1B[1?mx"), ["x"]);
}

#[test]
fn a_control_byte_inside_a_control_sequence_is_told_at_once_and_the_sequence_goes_on() {
    assert_eq!(read(b"\x1B[2\nC"), ["^0A", "CSI 2C"]);
    assert_eq!(read(b"\x1B\n[2C"), ["^0A", "CSI 2C"]);
}

#[test]
fn a_sequence_that_is_cut_off_has_no_effect() {
    assert_eq!(read(b"\x1B[31\x18m"), ["m"]);
    assert_eq!(read(b"\x1B[31\x1Am"), ["m"]);
    assert_eq!(read(b"\x1B[3\x1B[1m"), ["CSI 1m"]);
}

#[test]
fn nothing_of_a_sequence_is_left_for_the_next() {
    assert_eq!(
        read(b"\x1B[?1;2 q\x1B[m\x1B7"),
        ["CSI ?1;2 q", "CSI m", "ESC 7"]
    );
}

#[test]
fn an_escape_sequence_gives_its_intermediate_bytes_and_its_last_byte() {
    assert_eq!(
        read(b"\x1B7\x1B(B\x1B#8\x1B="),
        ["ESC 7", "ESC (B", "ESC #8", "ESC ="]
    );
}

#[test]
fn an_osc_is_given_when_bel_or_st_ends_it() {
    assert_eq!(read(b"\x1B]2;two\x07"), ["OSC 2;two"]);
    assert_eq!(read(b"\x1B]2;two\x1B\\"), ["OSC 2;two"]);
}

#[test]
fn an_osc_that_another_sequence_cuts_off_is_not_given() {
    assert_eq!(read(b"\x1B]2;two\x1B[1mx"), ["CSI 1m", "x"]);
    assert_eq!(read(b"\x1B]2;two\x18m"), ["m"]);
}

#[test]
fn nul_7f_and_control_bytes_are_no_part_of_a_string() {
    assert_eq!(read(b"\x1B]2;t\x00\x7F\nu\x1B\\"), ["OSC 2;tu"]);
    assert_eq!(read(b"\x1BP$q\x00m\x1B\\"), ["DCS $qm"]);
}

#[test]
fn a_byte_from_80_on_is_part_of_a_string() {
    assert_eq!(read(&[b"\x1B]2;", HAN, b"\x1B\\"].concat()), ["OSC 2;한"]);
}

#[test]
fn a_dcs_is_given_when_st_ends_it_and_not_at_a_bel() {
    assert_eq!(read(b"\x1BP$qm\x1B\\"), ["DCS $qm"]);
    assert_eq!(read(b"\x1BP$qm\x07\x18x"), ["x"]);
}

#[test]
fn each_string_begins_empty() {
    assert_eq!(
        read(b"\x1B]one\x07\x1B]two\x07\x1BPthree\x1B\\"),
        ["OSC one", "OSC two", "DCS three"]
    );
    assert_eq!(read(b"\x1B]one\x18\x1B]two\x07"), ["OSC two"]);
}

#[test]
fn a_string_of_another_kind_is_read_to_its_end_and_not_given() {
    assert_eq!(read(b"\x1B_Gpicture\x1B\\\x1B^a\x1B\\\x1BXb\x1B\\x"), ["x"]);
}

#[test]
fn an_osc_of_4096_bytes_is_given_and_one_of_4097_is_not() {
    for end in [&b"\x07"[..], &b"\x1B\\"[..]] {
        assert_eq!(
            count_of_strings(&read(&string_of(b"\x1B]2;", 4_096, end))),
            1
        );
        assert_eq!(read(&string_of(b"\x1B]2;", 4_097, end)), ["x"]);
    }
}

#[test]
fn a_dcs_of_4096_bytes_is_given_and_one_of_4097_is_not() {
    assert_eq!(
        count_of_strings(&read(&string_of(b"\x1BP$q", 4_096, b"\x1B\\"))),
        1
    );
    assert_eq!(read(&string_of(b"\x1BP$q", 4_097, b"\x1B\\")), ["x"]);
    assert_eq!(read(&string_of(b"\x1BP52;", 4_097, b"\x1B\\")), ["x"]);
}

#[test]
fn a_clipboard_of_1400000_bytes_is_given_and_one_byte_more_is_not() {
    assert_eq!(
        count_of_strings(&read(&string_of(b"\x1B]52;c;", 1_400_000, b"\x1B\\"))),
        1
    );
    assert_eq!(read(&string_of(b"\x1B]52;c;", 1_400_001, b"\x1B\\")), ["x"]);
}

#[test]
fn the_bytes_that_a_string_drops_count_towards_its_limit() {
    let dropped = [b"\x1B]2;", &b"\x00".repeat(4_091)[..], b"\x1B\\x"].concat();
    assert_eq!(read(&dropped), ["x"]);
}

#[test]
fn a_string_past_its_limit_is_not_given_when_it_ends_later() {
    assert_eq!(read(&string_of(b"\x1B]2;", 100_000, b"\x07")), ["x"]);
}
