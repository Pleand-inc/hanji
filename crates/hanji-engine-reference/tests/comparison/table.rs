#![cfg(test)]

use hanji_engine::terminal::Size;
use hanji_engine_reference::comparison::{BYTES_OF_A_PART, compare, compare_with};
use hanji_engine_reference::pieces::{Piece, Stream};
use hanji_engine_reference::report::{Outcome, Report, Row, TABLE};

fn stream_of(size: (u16, u16), output: &[u8]) -> Stream {
    let (columns, rows) = size;
    Stream::of_output(Size { columns, rows }, output)
}

fn then(mut stream: Stream, size: (u16, u16), output: &[u8]) -> Stream {
    let (columns, rows) = size;
    stream.pieces.extend([
        Piece::Size(Size { columns, rows }),
        Piece::Output(output.to_vec()),
    ]);
    stream
}

fn report_without(row: Row, stream: &Stream) -> Report {
    let others = TABLE
        .into_iter()
        .filter(|other| *other != row)
        .collect::<Vec<_>>();
    compare_with(stream, BYTES_OF_A_PART, &others).unwrap()
}

fn assert_that_the_screens_are_the_same(row: Row, stream: &Stream, offsets: &[usize]) {
    let report = compare(stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
    assert_eq!(report.offsets_of(row), offsets, "{report}");
}

fn assert_that_only_the_row_explains(row: Row, stream: &Stream, offsets: &[usize]) {
    assert_that_the_screens_are_the_same(row, stream, offsets);
    let without = report_without(row, stream);
    assert!(!without.has_no_fault(), "{row} was not needed: {without}");
}

fn assert_that_the_comparison_is_left_at(row: Row, stream: &Stream, offset: usize) {
    let report = compare(stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset },
        "{report}"
    );
    let without = report_without(row, stream);
    assert!(!without.has_no_fault(), "{row} was not needed: {without}");
}

fn assert_that_no_row_is_needed(stream: &Stream) {
    let report = compare(stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
    assert_eq!(report.allowed, [], "{report}");
}

fn assert_that_a_difference_is_told(report: &Report) {
    assert!(
        matches!(report.outcome, Outcome::Differs { .. }),
        "{report}"
    );
}

#[test]
fn an_erasure_while_a_wrap_is_pending() {
    let row = Row::ErasureAtAPendingWrap;
    assert_that_only_the_row_explains(row, &stream_of((5, 3), b"abcde\x1B[K"), &[5]);
    assert_that_only_the_row_explains(row, &stream_of((5, 3), b"abcde\x1B[J"), &[5]);
    assert_that_only_the_row_explains(row, &stream_of((5, 1), b"abcde\x1B[J"), &[5]);
    assert_that_only_the_row_explains(
        row,
        &stream_of((5, 3), "\x1B[31mabc한\x1B[J한".as_bytes()),
        &[11],
    );
}

#[test]
fn a_string_that_another_sequence_cuts_off() {
    assert_that_only_the_row_explains(
        Row::StringCutOff,
        &stream_of((9, 3), b"ab\x1B]133;A\x1B[1mc"),
        &[2],
    );
}

#[test]
fn a_string_that_cancel_or_substitute_cuts_off_needs_no_row() {
    assert_that_no_row_is_needed(&stream_of((9, 3), b"ab\x1B]133;A\x18c"));
    assert_that_no_row_is_needed(&stream_of((9, 3), b"ab\x1B]133;A\x1Ac"));
}

#[test]
fn a_byte_from_80_on_inside_a_sequence() {
    let row = Row::ByteInsideASequence;
    assert_that_only_the_row_explains(row, &stream_of((9, 3), b"\x1B[3\x85x"), &[0]);
    assert_that_only_the_row_explains(row, &stream_of((9, 3), b"\x1BP1\x9Cb\x1B\\c"), &[0]);
    assert_that_only_the_row_explains(row, &stream_of((9, 3), b"\x1B_a\x9Cb\x1B\\c"), &[0]);
}

#[test]
fn a_byte_from_80_on_inside_an_osc_needs_no_row() {
    assert_that_no_row_is_needed(&stream_of((9, 3), b"\x1B]2;a\x9Cb\x07c"));
}

#[test]
fn the_alternate_screen_after_an_earlier_use() {
    assert_that_only_the_row_explains(
        Row::EarlierContentOfTheAlternateScreen,
        &stream_of((9, 3), b"\x1B[?47hab\x1B[?47l\x1B[?47h"),
        &[14],
    );
}

#[test]
fn a_pending_wrap_at_a_switch_to_the_alternate_screen_between_the_margins() {
    let output = b"\x1B[?47h\x1B[?47l\x1B[2;3rxxxxx\x1B[?1049hx";
    let report = compare(&stream_of((5, 3), output), BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_switch_to_the_screen_in_use() {
    let row = Row::EarlierContentOfTheAlternateScreen;
    let on_the_alternate = stream_of((9, 3), b"\x1B[?1049hab\x1B[?1049h");
    assert_that_only_the_row_explains(row, &on_the_alternate, &[10]);
    let on_the_main = stream_of((9, 3), b"\x1B7ab\x1B[?1049;25l");
    assert_that_only_the_row_explains(row, &on_the_main, &[4]);
}

#[test]
fn the_keyboard_stack_of_the_alternate_screen() {
    assert_that_only_the_row_explains(
        Row::EarlierKeyboardOfTheAlternateScreen,
        &stream_of((9, 3), b"\x1B[?1049h\x1B[>1u\x1B[?1049l\x1B[?1049h"),
        &[21],
    );
}

#[test]
fn a_row_whose_continuation_was_erased_or_pushed_away() {
    for change in [b"\x1B[K".as_slice(), b"\x1B[@"] {
        let output = [b"abcdefg\x1B[2;1H", change].concat();
        let stream = then(stream_of((5, 3), &output), (10, 3), b"");
        assert_that_only_the_row_explains(Row::RowWithoutItsContinuation, &stream, &[13]);
    }
}

#[test]
fn a_row_that_is_ended_while_line_drawing_is_in_use_keeps_its_letters() {
    let stream = then(
        stream_of((5, 3), b"abcdefgh\x1B(0\x1B[J\x1B[2;1H\x1B[2K"),
        (10, 3),
        b"",
    );
    assert_that_only_the_row_explains(Row::RowWithoutItsContinuation, &stream, &[20]);
}

#[test]
fn a_character_that_is_written_over_one_like_itself_is_repeated_after_a_row_was_ended() {
    let stream = then(
        stream_of((4, 1), "\x1B[?7lba\u{BA74}\x1B[H".as_bytes()),
        (3, 2),
        b"\x1B[1;3Ha\x1B[1m\x1B[b",
    );
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn an_inserted_character_that_ends_a_row_is_repeated_as_itself() {
    let stream = then(
        stream_of((5, 3), b"abcdefgh\x1B[4h\x1B[1;2Hx\x1B[2b"),
        (10, 3),
        b"",
    );
    assert_that_only_the_row_explains(Row::RowWithoutItsContinuation, &stream, &[18]);
}

#[test]
fn a_character_is_repeated_as_itself_after_another_row_was_ended() {
    let stream = then(
        stream_of((5, 3), b"abcdefgh\x1B[2;1H\x1B[2K\x1B[2b"),
        (10, 3),
        b"",
    );
    assert_that_only_the_row_explains(Row::RowWithoutItsContinuation, &stream, &[14]);
}

#[test]
fn a_character_is_repeated_as_itself_after_a_prompt_was_ended() {
    let stream = then(
        stream_of(
            (5, 3),
            b"\x1B[2;1H\x1B]133;A\x1B\\$ \x1B[1;1Habcde\x1B7\x1B[3;1Hx\x1B8",
        ),
        (4, 3),
        b"\x1B[2b",
    );
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_row_of_the_history_whose_continuation_was_erased() {
    for (text, offset) in [
        (b"abcdef\x1B[1J".as_slice(), 10),
        (b"abcdef\x1B[2J\x1B[Hghijkl", 19),
    ] {
        let stream = then(stream_of((2, 2), text), (24, 2), b"");
        assert_that_the_comparison_is_left_at(Row::RowWithoutItsContinuation, &stream, offset);
    }
}

#[test]
fn an_empty_row_that_the_reference_joins_with_what_stands_beside_it() {
    let after_an_erasure = then(
        stream_of((8, 4), b"abcdefghijklmnopqrstuvwx\x1B[1J\x1B[4;1Hy\x1B[Hz"),
        (24, 8),
        b"",
    );
    let in_a_line_of_empty_cells = then(
        then(stream_of((19, 1), b"a\x1B[19G"), (9, 2), b"\x1B[1G\x1B[7X"),
        (34, 4),
        b"",
    );
    for (stream, offset) in [(after_an_erasure, 39), (in_a_line_of_empty_cells, 14)] {
        assert_that_the_comparison_is_left_at(Row::RowWithoutItsContinuation, &stream, offset);
    }
}

#[test]
fn a_line_that_ended_in_a_history_that_was_emptied_is_compared_again() {
    let stream = then(
        stream_of((2, 2), b"abcdef\x1B[1J\x1B[3J\x1B[Hghij"),
        (24, 2),
        b"",
    );
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_row_whose_continuation_was_written_over_needs_no_row() {
    assert_that_no_row_is_needed(&then(stream_of((5, 3), b"abcdefg\x1B[2;1HX"), (10, 3), b""));
}

#[test]
fn a_blank_of_line_drawing() {
    assert_that_only_the_row_explains(
        Row::BlankOfLineDrawing,
        &stream_of((9, 3), b"\x1B(0_q"),
        &[3],
    );
}

#[test]
fn an_erasure_at_a_marked_prompt() {
    let start = stream_of(
        (9, 3),
        b"a\r\nb\r\nc\r\nd\r\n\x1B]133;A\x1B\\$ ls\x1B[2J\x1B]133;C\x1B\\\x1B[3;1Hx",
    );
    assert_that_only_the_row_explains(
        Row::ErasureAtAMarkedPrompt,
        &then(start, (9, 6), b""),
        &[25],
    );
}

#[test]
fn a_marked_prompt_is_cleared_on_both_sides_at_a_change_of_the_columns() {
    let start = stream_of((9, 3), b"ab\r\n\x1B]133;A\x1B\\$ ls");
    assert_that_no_row_is_needed(&then(start, (7, 3), b"\x1B[3;1Hx"));
}

#[test]
fn a_character_of_more_than_16_points() {
    let text = format!("a{}b", "\u{301}".repeat(20));
    assert_that_only_the_row_explains(
        Row::CharacterOfManyPoints,
        &stream_of((9, 3), text.as_bytes()),
        &[31, 33, 35, 37, 39],
    );
}

#[test]
fn a_character_of_more_than_16_points_while_the_joining_is_off() {
    let marks = "\u{301}".repeat(15);
    for further in ["\u{1161}", "\u{11AB}", "\u{301}"] {
        let text = format!("\x1B[?2027lx{marks}{further}b");
        assert_that_only_the_row_explains(
            Row::CharacterOfManyPoints,
            &stream_of((9, 3), text.as_bytes()),
            &[39],
        );
    }
}

#[test]
fn a_code_point_that_joins_nothing_while_the_joining_is_off() {
    let row = Row::CodePointThatJoinsNothingWithoutClusters;
    let of_16_points = format!("x{}", "\u{301}".repeat(15));
    for (held, offset) in [("x", 9), ("x\u{FE0F}", 12), (&of_16_points, 39)] {
        let text = format!("\x1B[?2027l{held}\u{200B}y");
        assert_that_only_the_row_explains(row, &stream_of((9, 1), text.as_bytes()), &[offset]);
    }
}

#[test]
fn a_code_point_that_joins_nothing_needs_no_row_with_the_joining_on_or_with_nothing_before_it() {
    for output in ["x\u{200B}y", "\x1B[?2027l\u{200B}y"] {
        assert_that_no_row_is_needed(&stream_of((9, 1), output.as_bytes()));
    }
}

#[test]
fn a_difference_is_told_beside_a_code_point_that_joins_nothing_while_the_joining_is_off() {
    let stream = stream_of((9, 1), "\x1B[?2027lx\u{200B}\x1B(0_".as_bytes());
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn a_repeat_above_the_columns() {
    assert_that_only_the_row_explains(
        Row::RepeatAboveTheColumns,
        &stream_of((5, 4), b"x\x1B[12b"),
        &[1],
    );
}

#[test]
fn the_tab_stops_after_a_change_of_the_columns() {
    let stream = then(stream_of((10, 3), b"\x1B[4G\x1BH\r"), (20, 3), b"\t");
    assert_that_only_the_row_explains(Row::TabStopsAfterAChangeOfTheColumns, &stream, &[7]);
}

#[test]
fn a_change_of_the_columns_without_wrapping() {
    let row = Row::ChangeOfTheColumnsWithoutWrapping;
    let wrapped_before = then(stream_of((5, 3), b"abcdefgh\x1B[?7l"), (10, 3), b"");
    assert_that_only_the_row_explains(row, &wrapped_before, &[13]);
    let with_the_cursor_on_the_last_character =
        then(stream_of((5, 3), b"abcdefgh\x1B[?7lijk"), (10, 3), b"");
    assert_that_only_the_row_explains(row, &with_the_cursor_on_the_last_character, &[16]);
}

#[test]
fn the_three_em_dash() {
    assert_that_only_the_row_explains(
        Row::ThreeEmDash,
        &stream_of((9, 3), "\u{2E3B}x".as_bytes()),
        &[0],
    );
}

#[test]
fn a_byte_that_is_dropped() {
    let row = Row::DroppedByte;
    assert_that_only_the_row_explains(row, &stream_of((9, 3), b"a\x7Fb"), &[1]);
    let inside_a_character = stream_of((9, 3), b"\xE4\x00\x80\x80x");
    assert_that_only_the_row_explains(row, &inside_a_character, &[0]);
    assert_that_no_row_is_needed(&stream_of((9, 3), b"\x1B[3\x7FCx"));
}

#[test]
fn a_count_of_zero() {
    let row = Row::CountOfZero;
    for last in *b"IZLMSTPae" {
        let output = [b"ab\r\ncdef\r\ngh\x1B[2;2H\x1B[0".as_slice(), &[last], b"x"].concat();
        assert_that_only_the_row_explains(row, &stream_of((9, 3), &output), &[18]);
    }
}

#[test]
fn steps_down_past_the_bottom_margin() {
    assert_that_only_the_row_explains(
        Row::StepsDownPastTheMargin,
        &stream_of((9, 5), b"\x1B[1;3r\x1B[2;1H\x1B[3ex"),
        &[12],
    );
}

#[test]
fn a_stop_to_the_left_while_a_wrap_is_pending() {
    assert_that_only_the_row_explains(
        Row::StopToTheLeftAtAPendingWrap,
        &stream_of(
            (9, 3),
            b"\x1B[3gabcdefghi\x1B[9G\x1BH\x1B[1Gabcdefghi\x1B[Zx",
        ),
        &[32],
    );
}

#[test]
fn a_switch_to_the_main_screen_while_a_wrap_is_pending() {
    let row = Row::SwitchBackAtAPendingWrap;
    assert_that_only_the_row_explains(
        row,
        &stream_of((5, 3), b"\x1B[?1047habcde\x1B[?1047lx"),
        &[13],
    );
    assert_that_no_row_is_needed(&stream_of((5, 3), b"\x1B[?47habcde\x1B[?47lx"));
}

#[test]
fn a_character_in_the_last_column_from_before_the_wrapping_was_on() {
    assert_that_only_the_row_explains(
        Row::WrapFromBeforeTheWrappingWasOn,
        &stream_of((5, 3), b"\x1B[?7labcde\x1B[?7hx"),
        &[10],
    );
}

#[test]
fn a_wrap_that_is_hidden_when_the_cursor_is_saved_or_moved_or_its_row_is_emptied() {
    let row = Row::WrapFromBeforeTheWrappingWasOn;
    for (output, offset) in [
        (b"\x1B[?7labcde\x1B7\x1B[?7h\x1B8x".as_slice(), 10),
        (b"\x1B[?7labcde\x1B[s\x1B[?7h\x1B[ux", 10),
        (b"abcde\x1B[?7l\x1B[?1048h\x1B[?7h\x1B[?1048lx", 10),
        (b"\x1B[?7labcde\x1B[?1049h\x1B[?7h\x1B[?1049lx", 10),
        (b"\x1B[?7labcde\x1B[?47h\x1B[?7hx", 10),
        (b"\x1B[?7labcde\x1B[S\x1B[!px", 13),
    ] {
        assert_that_only_the_row_explains(row, &stream_of((5, 3), output), &[offset]);
    }
    let stream = stream_of((5, 3), b"\x1B[?7labcde\x1B[Z\x1B[!pxyzabcd");
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_pending_wrap_whose_character_was_scrolled_away_is_kept_at_an_erasure() {
    let row = Row::ErasureAtAPendingWrap;
    for (start, offset) in [
        (b"abcde\x1B[S\x1B[J".as_slice(), 8),
        (b"\x1B[1;2rabcde\x1B[S\x1B[J", 14),
        (b"\x1B[?47habcde\x1B[S\x1B[J", 14),
    ] {
        let output = [start, b"xy"].concat();
        assert_that_only_the_row_explains(row, &stream_of((5, 3), &output), &[offset]);
    }
    let stream = stream_of((5, 3), b"abcde\x1B[S\x1B[J\x1B[?47h\x1B[1;1H");
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_size_that_is_the_one_in_use_ends_no_picture() {
    let stream = then(stream_of((5, 3), b"\x1B[?2026ha"), (5, 3), b"b");
    assert_that_no_row_is_needed(&stream);
}

#[test]
fn an_inserted_character_that_takes_a_second_cell_later() {
    let row = Row::InsertionOfAWideCharacter;
    let grows = "abcd\r\x1B[4h\u{2764}\u{FE0F}";
    assert_that_only_the_row_explains(row, &stream_of((9, 3), grows.as_bytes()), &[12]);
    let goes_on = "abcd\x1B[2;1Hef\x1B[1;5H\x1B[4h\u{D55C}";
    assert_that_only_the_row_explains(row, &stream_of((5, 3), goes_on.as_bytes()), &[22]);
    for is_repeated in [
        "\x1B[2;1Hxyz\x1B[1;1H\x1B[4h\u{D55C}\x1B[2b",
        "\x1B[3;1Hxyz\x1B[1;1H\x1B[4h\u{D55C}\x1B[9b",
    ] {
        assert_that_only_the_row_explains(row, &stream_of((5, 3), is_repeated.as_bytes()), &[22]);
    }
}

#[test]
fn an_inserted_character_that_goes_on_in_the_last_row_below_the_margins() {
    let row = Row::InsertionOfAWideCharacter;
    let start = "\x1B[1;2r\x1B[3;1Habcd\x1B[4h\x1B[3;5H";
    for (text, offset) in [("\u{D55C}x", 26), ("\u{2764}\u{FE0F}x", 29)] {
        let output = [start, text].concat();
        assert_that_only_the_row_explains(row, &stream_of((5, 3), output.as_bytes()), &[offset]);
    }
    let is_repeated = "\x1B[1;2r\x1B[3;1Habcd\u{D55C}\x1B[4h\x1B[3;5H\x1B[bx";
    assert_that_only_the_row_explains(row, &stream_of((5, 3), is_repeated.as_bytes()), &[29]);
    let pushes_a_gap_out = "\x1B[1;2r\x1B[3;1H\x1B[4h\x1B[4m\u{D55C}\u{AE00}";
    assert_that_only_the_row_explains(row, &stream_of((3, 3), pushes_a_gap_out.as_bytes()), &[23]);
}

#[test]
fn a_character_that_a_later_code_point_makes_wide_after_a_change_of_the_look() {
    let row = Row::CharacterThatGetsWiderAfterAChangeOfTheLook;
    for (output, offset) in [
        ("\u{2764}\x1B[1m\u{FE0F}x", 7),
        ("\u{2764}\x1B[44m\u{FE0F}x", 8),
        ("x\u{231A}\u{FE0E}\x1B[1m\u{200D}\u{1F33E}x", 14),
        ("abcd\r\x1B[4h\u{2764}\x1B[1m\u{FE0F}x", 16),
        ("abcd\x1B[4m\u{2764}\x1B[1m\u{FE0F}x", 15),
        ("abcd\x1B[4h\x1B[4m\u{2764}\x1B[1m\u{FE0F}x", 19),
    ] {
        assert_that_only_the_row_explains(row, &stream_of((5, 3), output.as_bytes()), &[offset]);
    }
}

#[test]
fn a_character_that_gets_wider_leaves_the_rest_of_its_row() {
    let row = Row::CharacterThatGetsWiderAfterAChangeOfTheLook;
    let before_a_wide_one = "x\u{1F33E}\x1B[H\u{2764}\x1B[40m\u{200D}\u{1F33E}";
    assert_that_only_the_row_explains(row, &stream_of((3, 1), before_a_wide_one.as_bytes()), &[19]);
    let in_a_row_that_goes_on = then(
        stream_of((3, 3), "\u{2764}xxx\x1B[1;2H\x1B[1m\u{FE0F}".as_bytes()),
        (6, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &in_a_row_that_goes_on, &[16]);
}

#[test]
fn a_character_that_gets_wider_in_its_look_or_narrower_in_another_needs_no_row() {
    for output in [
        "\x1B[1m\u{2764}\x1B[m\x1B[1m\u{FE0F}x",
        "x\u{231A}\x1B[1m\u{FE0E}x",
    ] {
        assert_that_no_row_is_needed(&stream_of((9, 3), output.as_bytes()));
    }
}

#[test]
fn a_difference_is_told_beside_a_character_that_gets_wider_after_a_change_of_the_look() {
    let stream = stream_of((9, 3), "\u{2764}\x1B[1m\u{FE0F}\x1B(0_".as_bytes());
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn a_selector_behind_a_character_that_is_no_pictograph_while_the_joining_is_off() {
    let row = Row::SelectorBehindNoPictograph;
    let output = "\x1B[?2027lx\u{FE0F}y#\u{FE0E}z";
    assert_that_only_the_row_explains(row, &stream_of((9, 3), output.as_bytes()), &[9, 14]);
    let behind_pictographs = "\x1B[?2027l\u{2764}\u{FE0F}\u{1F33E}\u{FE0E}x";
    assert_that_no_row_is_needed(&stream_of((9, 3), behind_pictographs.as_bytes()));
}

#[test]
fn a_character_from_before_a_change_of_the_joining_that_a_code_point_joins() {
    for output in [
        "\x1B[?2027l\u{2764}\u{FE0F}\x1B[?2027h\u{301}x",
        "\x1B[?2027l\u{231A}\u{FE0E}\x1B[?2027h\u{301}x",
        "\u{2764}\u{FE0F}\x1B[?2027l\u{301}x",
    ] {
        assert_that_no_row_is_needed(&stream_of((9, 3), output.as_bytes()));
    }
}

#[test]
fn a_later_code_point_that_would_take_a_cell_alone() {
    assert_that_only_the_row_explains(
        Row::WidthOfALaterCodePoint,
        &stream_of((9, 3), "\u{915}\u{93F}x".as_bytes()),
        &[3],
    );
}

#[test]
fn the_cell_before_a_character_that_gets_narrower() {
    let row = Row::GapBeforeANarrowerCharacter;
    let on_the_screen = then(
        stream_of((5, 3), "abcd\u{231A}\u{FE0E}".as_bytes()),
        (10, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &on_the_screen, &[7]);
    let in_the_history = then(
        stream_of((5, 1), "abcd\u{231A}\u{FE0E}".as_bytes()),
        (10, 3),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &in_the_history, 10);
    let whose_place_a_wide_character_took_again = then(
        stream_of(
            (2, 3),
            "x\u{231A}\u{FE0E}\x1B[Z\u{754C}\u{9762}\x1B[3;1H ".as_bytes(),
        ),
        (3, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &whose_place_a_wide_character_took_again, &[4]);
}

#[test]
fn the_background_of_a_cell_that_is_left_empty() {
    let row = Row::BackgroundOfAnEmptyCell;
    let behind_a_narrower_character = then(
        stream_of((5, 3), "\x1B[41mabc\u{231A}\u{FE0E}\x1B[m\r\n".as_bytes()),
        (7, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &behind_a_narrower_character, &[11]);
    let before_a_character_that_left = then(
        stream_of((5, 3), "\x1B[41mabcd\u{D55C}\x1B[m\x1B[2T".as_bytes()),
        (7, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &before_a_character_that_left, &[15]);
}

#[test]
fn code_points_that_unicode_joins_or_divides() {
    let row = Row::CodePointsThatUnicodeJoins;
    let joined = stream_of((9, 3), "\u{600}ax".as_bytes());
    assert_that_only_the_row_explains(row, &joined, &[2]);
    let divided = stream_of((9, 3), "\u{600}\u{2028}x".as_bytes());
    assert_that_only_the_row_explains(row, &divided, &[2]);
}

#[test]
fn a_three_em_dash_that_is_joined() {
    assert_that_only_the_row_explains(
        Row::WidthOfALaterCodePoint,
        &stream_of((9, 3), "\u{600}\u{2E3B}x".as_bytes()),
        &[2],
    );
}

#[test]
fn a_code_point_that_joins_nothing() {
    assert_that_only_the_row_explains(
        Row::CodePointThatJoinsNothing,
        &stream_of((9, 3), "\u{903}x".as_bytes()),
        &[0],
    );
}

#[test]
fn a_code_point_that_joins_what_stands_before_the_cursor() {
    let row = Row::CharacterThatACodePointJoins;
    let behind_a_first_half = "\u{D55C}\x1B[2G\u{301}";
    assert_that_only_the_row_explains(
        row,
        &stream_of((9, 3), behind_a_first_half.as_bytes()),
        &[7],
    );
    let in_the_last_column = "abcde\x1B[?7l\x1B[5G\u{301}";
    assert_that_only_the_row_explains(
        row,
        &stream_of((5, 3), in_the_last_column.as_bytes()),
        &[14],
    );
}

#[test]
fn a_repeat_of_a_character_of_several_code_points() {
    assert_that_only_the_row_explains(
        Row::RepeatOfAJoinedCharacter,
        &stream_of((9, 3), "e\u{301}\x1B[2b".as_bytes()),
        &[3],
    );
}

#[test]
fn a_repeat_of_a_character_that_joins_one_like_itself() {
    let row = Row::RepeatOfACharacterThatJoinsItself;
    for (character, offset) in [("\u{1112}", 3), ("\u{1F1F0}", 4)] {
        let output = [character, "\x1B[2bx"].concat();
        assert_that_only_the_row_explains(row, &stream_of((9, 3), output.as_bytes()), &[offset]);
    }
    let without_the_joining = "\x1B[?2027l\u{1F1F0}\x1B[2bx";
    assert_that_no_row_is_needed(&stream_of((9, 3), without_the_joining.as_bytes()));
}

#[test]
fn a_repeat_after_a_change_of_the_character_set() {
    let row = Row::RepeatAfterAChangeOfTheCharacterSet;
    let to_letters = stream_of((9, 3), b"\x1B(0q\x1B(B\x1B[2b");
    assert_that_only_the_row_explains(row, &to_letters, &[7]);
    let to_line_drawing = stream_of((9, 3), b"q\x1B(0\x1B[2b");
    assert_that_only_the_row_explains(row, &to_line_drawing, &[4]);
    let to_the_second_set = stream_of((9, 3), b"\x1B)0q\x0E\x1B[2b");
    assert_that_only_the_row_explains(row, &to_the_second_set, &[5]);
    let with_a_restored_cursor = stream_of((9, 3), b"\x1B7\x1B(0q\x1B8\x1B[2b");
    assert_that_only_the_row_explains(row, &with_a_restored_cursor, &[8]);
}

#[test]
fn a_repeat_in_the_character_set_of_the_character_needs_no_row() {
    for output in [
        b"\x1B(0q\x1B[2b".as_slice(),
        b"q\x1B(0\x1B(B\x1B[2b",
        b"_\x1B(0\x1B[2b",
        b"Q\x1B(0\x1B[2b",
    ] {
        assert_that_no_row_is_needed(&stream_of((9, 3), output));
    }
}

#[test]
fn a_cursor_that_is_restored_outside_the_margins() {
    let row = Row::CursorRestoredOutsideTheMargins;
    for (output, offset) in [
        (b"\x1B[?6h\x1B[5;4H\x1B7\x1B[2;3r\x1B8x".as_slice(), 19),
        (b"\x1B[?6h\x1B[1;4H\x1B7\x1B[3;4r\x1B8x", 19),
        (b"\x1B[?6h\x1B[5;4H\x1B[s\x1B[2;3r\x1B[ux", 20),
        (b"\x1B[?6h\x1B[5;4H\x1B[?1048h\x1B[2;3r\x1B[?1048lx", 25),
        (b"\x1B[?6h\x1B[5;4H\x1B[?1049h\x1B[2;3r\x1B[?1049lx", 25),
        (b"\x1B[?6h\x1B[5;1Habcdefghi\x1B7\x1B[2;3r\x1B8x", 28),
    ] {
        assert_that_only_the_row_explains(row, &stream_of((9, 5), output), &[offset]);
    }
}

#[test]
fn a_restored_cursor_that_no_margin_moves_needs_no_row() {
    for output in [
        b"\x1B[5;4H\x1B7\x1B[2;3r\x1B8x".as_slice(),
        b"\x1B[?6h\x1B[3;4H\x1B7\x1B[2;3r\x1B8x",
    ] {
        assert_that_no_row_is_needed(&stream_of((9, 5), output));
    }
}

#[test]
fn a_report_of_the_mouse_while_another_is_in_force() {
    let row = Row::OneReportOfTheMouseAfterAnother;
    assert_that_only_the_row_explains(
        row,
        &stream_of((9, 3), b"\x1B[?1002h\x1B[?1000h\x1B[?1000l"),
        &[8],
    );
    for output in [
        b"\x1B[?1002h\x1B[?1000l".as_slice(),
        b"\x1B[?1002h\x1B[?1000h",
        b"\x1B[?1000h\x1B[?1003h",
    ] {
        assert_that_only_the_row_explains(row, &stream_of((9, 3), output), &[8]);
    }
    for output in [b"\x1B[?1000;1002h".as_slice(), b"\x1B[?1003;1000h"] {
        assert_that_only_the_row_explains(row, &stream_of((9, 3), output), &[0]);
    }
}

#[test]
fn the_second_cell_of_a_wide_character_has_the_look_of_the_reference() {
    for output in [
        "\x1B[1;44m\u{D55C}\x1B[m",
        "\x1B[4:3;31ma\x1B[m\r\x1B[7m\u{D55C}\x1B[m",
        "\x1B[48;2;1;2;3m\u{D55C}\x1B[m\r\x1B[@",
    ] {
        assert_that_no_row_is_needed(&stream_of((9, 3), output.as_bytes()));
    }
}

#[test]
fn a_marked_prompt_at_a_change_of_the_size() {
    let row = Row::PromptAtAChangeOfTheSize;
    let with_the_cursor_above_it = then(
        stream_of((9, 3), b"ab\r\n\x1B]133;A\x1B\\$ ls\x1B[1;1H"),
        (7, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &with_the_cursor_above_it, &[23]);
    let with_a_row_in_the_history = then(stream_of((2, 1), b"\x1B]133;A\x1B\\abcd"), (15, 10), b"");
    assert_that_only_the_row_explains(row, &with_a_row_in_the_history, &[13]);
    let when_the_rows_alone_change = then(stream_of((5, 3), b"\x1B]133;A\x1B\\ab"), (5, 1), b"");
    assert_that_only_the_row_explains(row, &when_the_rows_alone_change, &[11]);
    let behind_a_line_that_goes_on = then(
        stream_of((3, 2), b"x\x1B]133;A\x1B\\\x1B[1;1Habcdefghi"),
        (23, 7),
        b"",
    );
    assert_that_only_the_row_explains(row, &behind_a_line_that_goes_on, &[25]);
    let in_the_history_behind_a_line_that_goes_on = then(
        stream_of((2, 2), b"x\x1B]133;A\x1B\\\x1B8abcdefg"),
        (3, 6),
        b"",
    );
    let report = compare(&in_the_history_behind_a_line_that_goes_on, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
    let between_the_margins = then(
        stream_of((2, 3), b"\x1B[2;3rx\x1B]133;A\x1B\\\x1B]133;D\x1B\\xxxxx"),
        (3, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &between_the_margins, &[30]);
}

#[test]
fn a_cursor_on_a_wide_character_that_is_wrapped() {
    let stream = then(
        stream_of((6, 3), "abcd\u{D55C}\x1B[5G".as_bytes()),
        (5, 3),
        b"",
    );
    assert_that_only_the_row_explains(Row::CursorOnAWideCharacterThatIsWrapped, &stream, &[11]);
    let with_a_stop_of_the_program = then(
        stream_of((6, 3), "\x1B[3G\x1BH\rabcd\u{D55C}\x1B[5G".as_bytes()),
        (5, 3),
        b"\r\tx",
    );
    assert_that_only_the_row_explains(
        Row::CursorOnAWideCharacterThatIsWrapped,
        &with_a_stop_of_the_program,
        &[18],
    );
    let that_was_saved = then(
        stream_of((4, 1), "\x1B[2axxx\x1B7\u{D55C}".as_bytes()),
        (3, 2),
        b"\x1B8",
    );
    assert_that_only_the_row_explains(
        Row::CursorOnAWideCharacterThatIsWrapped,
        &that_was_saved,
        &[12],
    );
    let that_was_saved_before_two_sizes = then(
        then(
            stream_of((4, 4), b"x\x1B[4;4H\x1B[?1048h\x1B[2;1H"),
            (7, 4),
            "\x1B[6b\u{231A}\u{FE0E}\u{D55C}xxxxxxx\u{D55C}".as_bytes(),
        ),
        (6, 2),
        "\x1B[H\x1B[4h\u{D55C}\x1B[u".as_bytes(),
    );
    assert_that_only_the_row_explains(
        Row::CursorOnAWideCharacterThatIsWrapped,
        &that_was_saved_before_two_sizes,
        &[54],
    );
}

#[test]
fn the_rows_of_the_history_after_a_change_of_the_size() {
    let stream = then(
        stream_of((5, 3), b"a\r\nb\r\nc\r\nd\r\ne\r\nabcdefghi\x1B[1;1H"),
        (4, 5),
        b"",
    );
    assert_that_only_the_row_explains(Row::RowsAfterAChangeOfTheSize, &stream, &[30]);
}

#[test]
fn rows_with_a_background_that_the_reference_does_not_bring_back() {
    let stream = then(stream_of((9, 2), b"\x1B[44m\x1B[2T"), (2, 6), b"");
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 9);
}

#[test]
fn rows_with_a_background_that_push_the_text_out_in_the_reference() {
    let stream = then(stream_of((21, 2), b"\x1B[44m\x1B[2Tx"), (2, 11), b"");
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 10);
}

#[test]
fn a_saved_cursor_after_the_rows_of_the_history_were_placed() {
    let stream = then(
        then(
            stream_of((21, 2), b"\x1B7\x1B[20Cx\x1B[2;1H"),
            (4, 4),
            b"xxxxx\x1B[3A",
        ),
        (17, 3),
        b"\x1B8",
    );
    let row = Row::RowsAfterAChangeOfTheSize;
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset: 23 },
        "{report}"
    );
}

fn rows_with_a_background_that_the_reference_alone_lets_leave(output: &[u8]) -> Stream {
    then(
        stream_of((3, 3), b"\x1B[2;1H\x1B7\x1B[44m\x1B[3T\x1B[1;1H"),
        (2, 4),
        output,
    )
}

#[test]
fn a_saved_cursor_beside_rows_with_a_background_that_the_reference_alone_let_leave() {
    let stream = rows_with_a_background_that_the_reference_alone_lets_leave(b"\x1B8");
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 23);
}

#[test]
fn a_difference_is_told_beside_rows_with_a_background_that_the_reference_alone_let_leave() {
    let stream = rows_with_a_background_that_the_reference_alone_lets_leave(b"\x1B(0_");
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn the_margins_stay_when_the_rows_of_the_main_screen_are_placed_at_the_switch_back() {
    let stream = then(
        stream_of((2, 2), b"xxxx \x1B[1;0r\x1B[?1047h"),
        (2, 3),
        b"\x1B[1;2r\x1B[?1049lxxxxx",
    );
    assert_that_only_the_row_explains(Row::RowsAfterAChangeOfTheSize, &stream, &[25]);
}

#[test]
fn a_line_whose_rows_in_the_history_the_reference_joins_with_what_follows() {
    let row = Row::RowWithoutItsContinuation;
    let above_a_deleted_row = then(
        then(stream_of((5, 1), b"xxxxx\x1BMyyy\x1B[H"), (2, 2), b"\x1B[M"),
        (3, 3),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &above_a_deleted_row, 16);
    let of_empty_cells_up_to_the_cursor = then(
        then(stream_of((7, 2), b"xxxxxx\x1BM"), (2, 1), b""),
        (4, 3),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &of_empty_cells_up_to_the_cursor, 8);
    let ended_by_a_repeat = then(
        stream_of((7, 1), "\x1B[6C\u{D55C}\x1B[0D\x1B[6b".as_bytes()),
        (4, 1),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &ended_by_a_repeat, 15);
}

#[test]
fn a_difference_from_before_a_change_of_the_size_is_told_where_the_lines_are_parted() {
    let stream = then(
        stream_of((2, 2), b"abcdef\x1B[1J\x1B[2;1H\x1B(0_"),
        (24, 2),
        b"",
    );
    let report = report_without(Row::BlankOfLineDrawing, &stream);
    assert!(
        matches!(report.outcome, Outcome::Differs { .. }),
        "{report}"
    );
}

#[test]
fn a_difference_is_told_where_the_comparison_would_be_left_at_the_next_step() {
    let stream = then(
        then(
            stream_of((21, 2), b"\x1B7\x1B[20Cx\x1B[2;1H"),
            (4, 4),
            b"xxxxx\x1B[3A",
        ),
        (17, 3),
        b"\x1B(0_\x1B8",
    );
    let others = TABLE
        .into_iter()
        .filter(|row| *row != Row::BlankOfLineDrawing)
        .collect::<Vec<_>>();
    let report = compare_with(&stream, 1, &others).unwrap();
    assert!(
        matches!(report.outcome, Outcome::Differs { .. }),
        "{report}"
    );
}

#[test]
fn a_difference_in_a_look_alone_is_told_where_the_lines_can_be_parted() {
    let stream = then(
        then(
            stream_of((5, 1), b"xxxxx\x1BMyyy\x1B[H"),
            (2, 2),
            "\x1B[M\n\n\n\n\n\n\x1B[41m\r\u{231A}\u{FE0E}\x1B[m\r\n".as_bytes(),
        ),
        (3, 2),
        b"",
    );
    let report = report_without(Row::BackgroundOfAnEmptyCell, &stream);
    assert!(
        matches!(report.outcome, Outcome::Differs { .. }),
        "{report}"
    );
}

#[test]
fn a_row_that_is_ended_in_the_reference_keeps_the_gap_above_it_and_the_character_beside_it() {
    let row = Row::RowWithoutItsContinuation;
    let below_a_gap_with_a_look = then(
        stream_of(
            (3, 3),
            "\u{D55C}\x1B[4m\u{D55C}\u{D55C}\x1B[H\x1B[3;1H ".as_bytes(),
        ),
        (2, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &below_a_gap_with_a_look, &[22]);
    let below_an_empty_row_whose_wrap_was_pending = then(
        stream_of((2, 1), b""),
        (2, 3),
        "\u{D55C}\x1B[4:3m\x1B[T\u{D55C}\u{D55C}\x1B[@".as_bytes(),
    );
    let report = compare(&below_an_empty_row_whose_wrap_was_pending, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
    assert_eq!(report.offsets_of(row), [18], "{report}");
    let behind_a_character_that_joins = then(
        stream_of((4, 2), "\u{D55C}\x1B[2b\x1B[4h\x1B[1;2r\u{1112}".as_bytes()),
        (6, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &behind_a_character_that_joins, &[17]);
    let of_several_code_points_without_wrapping = then(
        stream_of((2, 1), b""),
        (2, 2),
        "\x1B[?2027l\x1B[Ix\u{301}x\x1B[H\x1B[2d\x1B[?7l  ".as_bytes(),
    );
    let report = compare(&of_several_code_points_without_wrapping, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
    assert_eq!(report.offsets_of(row), [27], "{report}");
}

#[test]
fn a_gap_before_a_narrower_character_whose_rows_came_back_from_the_history() {
    let stream = then(
        then(
            stream_of((3, 1), "\u{D55C}\u{D55C}\x1B[Hx".as_bytes()),
            (3, 2),
            b"\x1B[H",
        ),
        (4, 1),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::GapBeforeANarrowerCharacter, &stream, 13);
}

#[test]
fn a_gap_before_a_narrower_character_that_pushed_the_wide_one_away() {
    let row = Row::GapBeforeANarrowerCharacter;
    let inserted = "\x1B[3;1Hab\u{D55C}\x1B[2;1Hxyz\x1B[S\x1B[4hq";
    let on_the_screen = then(stream_of((3, 4), inserted.as_bytes()), (9, 4), b"");
    assert_that_the_comparison_is_left_at(row, &on_the_screen, 28);
    let that_left = [inserted, "\x1B[4;1H\n\n\n"].concat();
    let in_the_history = then(stream_of((3, 4), that_left.as_bytes()), (9, 9), b"");
    assert_that_the_comparison_is_left_at(row, &in_the_history, 37);
}

#[test]
fn a_character_that_gets_narrower_on_a_background_in_a_row_that_goes_on() {
    let stream = then(
        stream_of((3, 3), "xxxx\x1B[44m\x1B[H\u{231A}\u{FE0E}".as_bytes()),
        (2, 3),
        b"",
    );
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn the_look_of_the_cell_behind_a_character_that_gets_narrower_without_wrapping() {
    let output = "abc\x1B[?7l\x1B[7m\x1B[1G\u{231A}\u{FE0E}";
    let report = compare(&stream_of((3, 1), output.as_bytes()), BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_saved_cursor_below_the_text() {
    let stream = then(
        stream_of((5, 5), b"a\r\nb\r\nc\x1B[5;1H\x1B7\x1B[1;1H"),
        (5, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::SavedCursorBelowTheText, &stream, 21);
    let that_leaves_no_row_on_the_screen = then(
        then(stream_of((2, 3), b"x\x1B[3;1H\x1B7\x1B[2;1H"), (2, 1), b"x"),
        (2, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(
        Row::SavedCursorBelowTheText,
        &that_leaves_no_row_on_the_screen,
        15,
    );
}

#[test]
fn a_saved_cursor_below_rows_with_a_background_alone() {
    let rows_of_four_colors = b"\x1B[44m\x1B[K\x1B[43m\x1B[L\x1B[42m\x1B[L\x1B[41m\x1B[L";
    let saved_in_the_fifth_row = b"\x1B[m\x1B[5;1H\x1B7\x1B[1;1H";
    let output = [rows_of_four_colors.as_slice(), saved_in_the_fifth_row].concat();
    let stream = then(stream_of((5, 5), &output), (5, 2), b"");
    let row = Row::SavedCursorBelowTheText;
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset: 49 },
        "{report}"
    );
}

#[test]
fn a_cursor_whose_row_left_at_a_change_of_the_size() {
    let stream = then(
        stream_of((5, 4), b"a\r\nb\r\nc\r\nd\x1B[1;4H"),
        (5, 2),
        b"x",
    );
    assert_that_only_the_row_explains(Row::ColumnOfACursorWhoseRowLeft, &stream, &[16]);
    let that_was_saved_before_the_alternate_screen = then(
        then(
            then(
                stream_of((2, 1), b"\x1B[s "),
                (3, 2),
                b"xxx x \x1B[d\x1B[?47h",
            ),
            (4, 2),
            b"",
        ),
        (2, 3),
        b"\x1B[?1049l",
    );
    assert_that_the_comparison_is_left_at(
        Row::ColumnOfACursorWhoseRowLeft,
        &that_was_saved_before_the_alternate_screen,
        19,
    );
}

#[test]
fn a_line_of_the_history_of_the_reference_alone_that_ends_in_an_empty_row() {
    let stream = then(
        then(
            then(
                stream_of((11, 8), b"\x1B[8dx\x1B[6;11H\x1B[?1049h"),
                (2, 1),
                b"",
            ),
            (4, 1),
            b"\x1B[?1049l",
        ),
        (3, 1),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::RowWithoutItsContinuation, &stream, 28);
}

#[test]
fn rows_that_were_placed_in_other_lines_at_the_next_change_of_the_size() {
    let after_two_sizes_under_the_alternate_screen = then(
        then(
            then(
                stream_of(
                    (9, 1),
                    "\x1B[1;9Hxxxx\u{D55C}\u{D55C}\x1B[0G\x1B[?1047h".as_bytes(),
                ),
                (5, 1),
                b"",
            ),
            (2, 3),
            b"\x1B[?47l\x1B[2;1H",
        ),
        (3, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(
        Row::RowsAfterAChangeOfTheSize,
        &after_two_sizes_under_the_alternate_screen,
        40,
    );
}

fn rows_that_go_on_inside_the_history_of_the_engine_alone() -> Stream {
    then(
        then(stream_of((2, 1), b"abcdef\x1B[1;1H\x1B[?47h"), (5, 1), b""),
        (2, 3),
        b"\x1B[3;2H\x1B[?47lghijklmn",
    )
}

fn empty_rows_that_went_under_the_alternate_screen() -> Stream {
    then(
        stream_of((5, 3), b"a\x1B[3;1H\x1B7\x1B[2;1H\x1B[?47h"),
        (5, 1),
        b"\x1B[?47lb",
    )
}

fn line_up_to_a_cursor_whose_row_left_under_the_alternate_screen() -> Stream {
    then(
        then(
            stream_of((6, 2), b"abcdefgh\x1B[1;6H\x1B[?47h"),
            (7, 1),
            b"",
        ),
        (9, 3),
        b"\x1B[?47l\x1B[3;1Hx",
    )
}

fn with_further_output(mut stream: Stream, output: &[u8]) -> Stream {
    stream.pieces.push(Piece::Output(output.to_vec()));
    stream
}

fn changed_in_the_next_use_of_the_alternate_screen(stream: Stream, size: (u16, u16)) -> Stream {
    then(
        with_further_output(stream, b"\x1B[?47h"),
        size,
        b"\x1B[?47l",
    )
}

#[test]
fn empty_cells_before_the_cursor_that_were_wrapped_under_the_alternate_screen() {
    let row = Row::CursorLeftBehindTheText;
    let stream = then(
        stream_of((6, 2), b"\x1B[6G\x1B[?1049h"),
        (2, 2),
        b"\x1B[?1049l\x1B[!pab",
    );
    let on_the_main_screen = then(stream.clone(), (6, 2), b"");
    assert_that_the_screens_are_the_same(row, &on_the_main_screen, &[12]);
    let in_the_next_use = changed_in_the_next_use_of_the_alternate_screen(stream, (6, 2));
    assert_that_the_screens_are_the_same(row, &in_the_next_use, &[12]);
}

#[test]
fn a_line_inside_the_history_that_goes_on_in_the_engine_alone() {
    let row = Row::RowsAfterAChangeOfTheSize;
    let stream = rows_that_go_on_inside_the_history_of_the_engine_alone();
    let on_the_main_screen = then(stream.clone(), (3, 2), b"");
    assert_that_the_comparison_is_left_at(row, &on_the_main_screen, 38);
    let in_the_next_use = changed_in_the_next_use_of_the_alternate_screen(stream, (3, 2));
    assert_that_the_comparison_is_left_at(row, &in_the_next_use, 44);
}

#[test]
fn empty_rows_with_a_saved_cursor_that_went_under_the_alternate_screen() {
    let row = Row::SavedCursorBelowTheText;
    let stream = empty_rows_that_went_under_the_alternate_screen();
    let on_the_main_screen = then(stream.clone(), (5, 3), b"");
    assert_that_the_comparison_is_left_at(row, &on_the_main_screen, 28);
    let in_the_next_use = changed_in_the_next_use_of_the_alternate_screen(stream, (5, 3));
    assert_that_the_comparison_is_left_at(row, &in_the_next_use, 34);
}

#[test]
fn a_line_that_goes_on_to_a_cursor_whose_row_left_under_the_alternate_screen() {
    let row = Row::ColumnOfACursorWhoseRowLeft;
    let stream = line_up_to_a_cursor_whose_row_left_under_the_alternate_screen();
    let on_the_main_screen = then(stream.clone(), (7, 3), b"");
    assert_that_the_comparison_is_left_at(row, &on_the_main_screen, 33);
    let in_the_next_use = changed_in_the_next_use_of_the_alternate_screen(stream, (7, 3));
    assert_that_the_comparison_is_left_at(row, &in_the_next_use, 39);
}

#[test]
fn a_line_of_the_history_that_the_reference_joins_under_the_alternate_screen() {
    let stream = changed_in_the_next_use_of_the_alternate_screen(
        then(stream_of((6, 2), b"\nb\x1B[1;9H"), (4, 1), b""),
        (3, 1),
    );
    assert_that_the_comparison_is_left_at(Row::RowWithoutItsContinuation, &stream, 14);
}

#[test]
fn a_difference_in_looks_alone_is_told_after_the_reference_joined_a_line_of_the_history() {
    let stream = changed_in_the_next_use_of_the_alternate_screen(
        then(
            stream_of((6, 2), b"\nb\x1B[1;9H"),
            (4, 1),
            "\x1B[1m\u{D55C}".as_bytes(),
        ),
        (2, 3),
    );
    assert_that_a_difference_is_told(&report_without(Row::LookOfAGapAtAChangeOfTheSize, &stream));
}

#[test]
fn a_difference_is_told_after_the_lines_came_to_differ_under_the_alternate_screen() {
    for stream in [
        rows_that_go_on_inside_the_history_of_the_engine_alone(),
        empty_rows_that_went_under_the_alternate_screen(),
        line_up_to_a_cursor_whose_row_left_under_the_alternate_screen(),
    ] {
        let with_a_difference = with_further_output(stream, b"\r\x1B(0_");
        assert_that_a_difference_is_told(&report_without(
            Row::BlankOfLineDrawing,
            &then(with_a_difference, (12, 3), b""),
        ));
    }
}

#[test]
fn a_difference_is_told_beside_a_saved_cursor_and_text_of_the_history_of_the_reference_alone() {
    let cleared_at_a_prompt = stream_of(
        (5, 2),
        b"\x1B7a\r\n\x1B]133;A\x1B\\$ ls\x1B[2J\x1B]133;C\x1B\\\x1B[1;1Ha\x1B[2;1Hb\x1B[1;2H",
    );
    let stream = then(then(cleared_at_a_prompt, (6, 2), b""), (6, 1), b"");
    let not_in_the_table = [
        Row::ErasureAtAMarkedPrompt,
        Row::ColumnOfACursorWhoseRowLeft,
    ];
    let others = TABLE
        .into_iter()
        .filter(|row| !not_in_the_table.contains(row))
        .collect::<Vec<_>>();
    let report = compare_with(&stream, BYTES_OF_A_PART, &others).unwrap();
    assert_that_a_difference_is_told(&report);
}

#[test]
fn a_difference_at_a_change_of_the_size_is_told_after_the_lines_that_differed_were_emptied() {
    let emptied = with_further_output(
        rows_that_go_on_inside_the_history_of_the_engine_alone(),
        b"\x1B[2J\x1B[3J\x1B[1;1Ha\x1B[2;1Hb\x1B[1;2H",
    );
    assert_that_a_difference_is_told(&report_without(
        Row::ColumnOfACursorWhoseRowLeft,
        &then(emptied, (6, 1), b""),
    ));
}

#[test]
fn a_cursor_in_the_first_place_whose_row_left_under_the_alternate_screen() {
    let stream = then(
        then(
            stream_of((5, 2), b"\x1B[4Cx\x1B]133;A\x1B\\\x1B[F\x1B[?1049h"),
            (2, 2),
            b"",
        ),
        (2, 3),
        b"\x1B[?1049l",
    );
    let row = Row::RowsAfterAChangeOfTheSize;
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset: 25 },
        "{report}"
    );
    let others = TABLE
        .into_iter()
        .filter(|other| ![row, Row::SavedCursorBelowTheText].contains(other))
        .collect::<Vec<_>>();
    let without = compare_with(&stream, BYTES_OF_A_PART, &others).unwrap();
    assert!(
        matches!(without.outcome, Outcome::Differs { .. }),
        "{without}"
    );
}

#[test]
fn a_step_up_above_the_margins_while_a_wrap_is_pending() {
    assert_that_only_the_row_explains(
        Row::StepUpAtAPendingWrap,
        &stream_of((9, 3), b"\x1B[2;3rxxxxxxxxx\x1BMx"),
        &[15],
    );
}

#[test]
fn an_erasure_inside_a_row_that_goes_on() {
    let row = Row::ErasureInsideARowThatGoesOn;
    let stream = then(stream_of((2, 2), b"xxx\x1B[H\x1B[X"), (3, 1), b"");
    assert_that_only_the_row_explains(row, &stream, &[6]);
    let before_a_gap_with_a_look = stream_of((3, 3), "\x1B[1mab\u{D55C}\x1B[H\x1B[X".as_bytes());
    assert_that_only_the_row_explains(row, &before_a_gap_with_a_look, &[12]);
}

#[test]
fn the_look_of_a_gap_at_a_change_of_the_size() {
    let row = Row::LookOfAGapAtAChangeOfTheSize;
    let stream = then(
        stream_of((4, 1), "\x1B[4G\x1B[1m\u{D55C}".as_bytes()),
        (2, 3),
        b"",
    );
    assert_that_only_the_row_explains(row, &stream, &[11]);
}

#[test]
fn the_look_of_a_gap_whose_row_ends() {
    let row = Row::LookOfAGapWhoseRowEnds;
    let whose_character_is_deleted = stream_of((2, 2), "\x1B[1mx\u{D55C}\x1B[P".as_bytes());
    assert_that_only_the_row_explains(row, &whose_character_is_deleted, &[8]);
    let that_a_deletion_moves = stream_of((5, 2), "\x1B[1mabcd\u{D55C}\x1B[H\x1B[P".as_bytes());
    assert_that_only_the_row_explains(row, &that_a_deletion_moves, &[14]);
    let before_an_erasure_in_the_last_row_below_the_margins = stream_of(
        (3, 3),
        "\x1B[1m\x1B[1;2r\x1B[3;3H\u{D55C}\x1B[G\x1B[X".as_bytes(),
    );
    assert_that_only_the_row_explains(
        row,
        &before_an_erasure_in_the_last_row_below_the_margins,
        &[22],
    );
}

#[test]
fn a_cursor_that_was_left_behind_the_text_of_the_main_screen() {
    let stream = then(
        stream_of((2, 1), "\u{D55C}x\x1B[?1049h".as_bytes()),
        (3, 2),
        b"\x1B[?1049l",
    );
    assert_that_only_the_row_explains(Row::CursorLeftBehindTheText, &stream, &[12]);
    let that_the_end_of_a_command_shows_again = then(
        stream_of((4, 1), b"\x1B]133;C\x1B\\x\x1B[4`\x1B[?1049h"),
        (2, 3),
        b"\x1B]133;A\x1B\\",
    );
    assert_that_only_the_row_explains(
        Row::CursorLeftBehindTheText,
        &that_the_end_of_a_command_shows_again,
        &[22],
    );
}

#[test]
fn a_cursor_with_a_pending_wrap_that_was_left_behind_the_text_of_the_main_screen() {
    for (restored, offset) in [("\x1B[?1049l", 21), ("\x1B[?47l\x1B8", 27)] {
        let stream = then(
            stream_of((3, 3), b"abcdef\x1B7\x1B[X\x1B8\x1B[?1049h"),
            (2, 3),
            restored.as_bytes(),
        );
        assert_that_only_the_row_explains(Row::CursorLeftBehindTheText, &stream, &[offset]);
    }
}

#[test]
fn a_saved_cursor_of_the_main_screen_after_two_changes_of_the_size_under_the_alternate_one() {
    let line_of_two_rows = b"\x1B[1;1Habcdefghijkl\x1B[4;1Hmnopqrstuvwx\x1B[H\x1B7\x1B[?1047h";
    let sizes = [
        ((8, 4), b"".as_slice()),
        ((10, 6), b""),
        ((8, 4), b"\x1B[?1047l\x1B8"),
    ];
    let stream = sizes.into_iter().fold(
        stream_of((10, 6), line_of_two_rows),
        |stream, (size, output)| then(stream, size, output),
    );
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 57);
}

#[test]
fn a_saved_cursor_of_the_alternate_screen_whose_row_left() {
    let stream = then(
        stream_of((2, 2), b"\x1B[?1049hxx\x1B[?1048h\x1B[2;1H"),
        (2, 1),
        b"\x1B8",
    );
    assert_that_only_the_row_explains(Row::SavedCursorOfTheAlternateScreen, &stream, &[24]);
}

#[test]
fn a_saved_cursor_of_an_alternate_screen_that_was_left_before_a_change_of_the_size() {
    let stream = then(
        stream_of(
            (2, 2),
            "\x1B[?1047h\u{D55C}\x1B7\x1B[e\x1B[?1049l".as_bytes(),
        ),
        (2, 1),
        b"\x1B[?1047h\x1B8",
    );
    assert_that_the_comparison_is_left_at(Row::EarlierContentOfTheAlternateScreen, &stream, 32);
}

#[test]
fn a_saved_cursor_below_the_text_and_the_cursor_of_the_alternate_screen() {
    let row = Row::SavedCursorBelowTheText;
    let on_an_empty_screen = then(
        stream_of((2, 3), b"\x1B[3;1H\x1B[?47h\x1B7\x1B[2;1H"),
        (2, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &on_an_empty_screen, 20);
    let below_a_cursor_with_a_pending_wrap = then(
        stream_of((9, 2), "\n\x1B[?47h\x1B7\x1B[1;8H\u{D55C}".as_bytes()),
        (2, 1),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &below_a_cursor_with_a_pending_wrap, 18);
    let saved_before_a_size_of_the_main_screen = then(
        then(
            stream_of((2, 3), b"cdefg\x1B[?1049h\x1B7\x1B[?47l\n"),
            (5, 3),
            b"\x1B[?47h",
        ),
        (2, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(row, &saved_before_a_size_of_the_main_screen, 28);
}

#[test]
fn a_difference_is_told_after_a_size_that_holds_the_saved_cursor_of_the_alternate_screen() {
    let stream = then(
        stream_of((2, 4), b"\x1B[?47h\x1B[2;1H\x1B7\x1B[1;1H"),
        (2, 2),
        b"\x1B(0_",
    );
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

fn saved_cursors_of_the_main_screen_that_are_restored_later() -> [(Row, Stream, usize); 3] {
    let restored_by_the_next_switch_back = b"\x1B[?47l\x1B[?47h\x1B[?1049l";
    [
        (
            Row::CursorLeftBehindTheText,
            then(
                stream_of((3, 1), b"ab\x1B[?1049h"),
                (2, 2),
                restored_by_the_next_switch_back,
            ),
            22,
        ),
        (
            Row::CursorLeftBehindTheText,
            then(
                stream_of((5, 1), b"\x1B[1;5H\x1B[?1049h"),
                (2, 2),
                b"\x1B[?47l\x1B8",
            ),
            20,
        ),
        (
            Row::CursorOnAWideCharacterThatIsWrapped,
            then(
                stream_of((3, 1), "\x1B[1;2Hxyz\x1B7\u{D55C}".as_bytes()),
                (5, 2),
                b"\x1B[?47h\x1B[?1049l",
            ),
            20,
        ),
    ]
}

#[test]
fn a_saved_cursor_of_the_main_screen_that_is_restored_later() {
    for (row, stream, offset) in saved_cursors_of_the_main_screen_that_are_restored_later() {
        assert_that_only_the_row_explains(row, &stream, &[offset]);
    }
}

#[test]
fn a_difference_is_told_after_a_saved_cursor_of_the_main_screen_was_restored_later() {
    for (_, stream, _) in saved_cursors_of_the_main_screen_that_are_restored_later() {
        let with_a_difference = with_further_output(stream, b"\x1B(0_");
        assert_that_a_difference_is_told(&report_without(
            Row::BlankOfLineDrawing,
            &with_a_difference,
        ));
    }
}

#[test]
fn a_saved_cursor_of_the_main_screen_that_is_restored_after_the_next_size_under_the_alternate_one()
{
    let back_and_forth = b"\x1B[?47l\x1B[?47h".as_slice();
    let sizes = [
        ((3, 2), b"".as_slice()),
        ((10, 2), back_and_forth),
        ((10, 1), b"\x1B[?1049l"),
    ];
    let stream = sizes.into_iter().fold(
        stream_of((2, 1), b"abc\x1B[?1049h"),
        |stream, (size, output)| then(stream, size, output),
    );
    assert_that_the_comparison_is_left_at(Row::CursorLeftBehindTheText, &stream, 23);
}

#[test]
fn a_saved_cursor_of_the_main_screen_whose_row_left_is_restored_twice() {
    let sizes = [
        ((3, 2), b"\x1B[?47l\x1B[?47h".as_slice()),
        ((2, 1), b"\x1B[?1049l\x1B8"),
    ];
    let stream = sizes.into_iter().fold(
        stream_of((6, 1), b"abcdeabcde\x1B[?1049h"),
        |stream, (size, output)| then(stream, size, output),
    );
    assert_that_the_screens_are_the_same(Row::ColumnOfACursorWhoseRowLeft, &stream, &[30]);
}

#[test]
fn a_cursor_that_was_restored_without_a_saved_one_is_not_a_saved_one() {
    let switched_back = then(stream_of((2, 1), b"\n\x1B[?47h"), (3, 1), b"\x1B[?1049l");
    assert_that_no_row_is_needed(&then(switched_back, (2, 2), b"\x1B8"));
}

fn fewer_empty_rows_in_the_history_of_the_reference(output: &[u8]) -> Stream {
    then(
        then(
            stream_of((2, 5), b"abc\x1B[5;1H"),
            (3, 2),
            b"\x1B[1;1H\x1B[?47h",
        ),
        (2, 3),
        output,
    )
}

#[test]
fn an_empty_row_that_is_in_the_history_of_the_engine_alone() {
    let that_comes_back = then(
        then(
            fewer_empty_rows_in_the_history_of_the_reference(b"\x1B[?47l"),
            (2, 1),
            b"x",
        ),
        (2, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &that_comes_back, 28);
    let above_a_saved_cursor = then(
        then(
            stream_of((4, 5), b"\x1B7xxxx\x1B[5;1H\r\n"),
            (2, 4),
            b"\x1B8\x1B[?47h",
        ),
        (3, 2),
        b"\x1B[?47l\x1B8",
    );
    assert_that_the_comparison_is_left_at(
        Row::RowsAfterAChangeOfTheSize,
        &above_a_saved_cursor,
        28,
    );
}

#[test]
fn a_cursor_saved_before_rows_that_came_back_is_restored_at_the_next_switch_back() {
    let sizes = [
        ((3, 6), b"\x0B\x1B[1;1H\x1B[4L\x1B[?47h".as_slice()),
        ((2, 2), b""),
        ((2, 4), b""),
        ((3, 3), b"\x1B[?47l\x1B[?47h\x1B[?1049l"),
    ];
    let stream = sizes.into_iter().fold(
        stream_of((2, 4), b"\x1B7xxxxxxxxxxx\x1B[2T\x0B"),
        |stream, (size, output)| then(stream, size, output),
    );
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 47);
}

#[test]
fn a_difference_is_told_beside_an_empty_row_in_the_history_of_the_engine_alone() {
    let stream = then(
        fewer_empty_rows_in_the_history_of_the_reference(b"\x1B[?47l\x1B(0_"),
        (2, 1),
        b"",
    );
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn a_cursor_whose_row_comes_back_from_the_history() {
    let row = Row::RowsAfterAChangeOfTheSize;
    let on_a_character = then(stream_of((3, 2), b"\r\nabcdefghi\x1B[1;1H"), (4, 4), b"x");
    assert_that_only_the_row_explains(row, &on_a_character, &[17]);
    let on_an_empty_cell_before_text = then(
        then(stream_of((6, 2), b"\x1B[2;6Habcd\x1B8"), (3, 2), b""),
        (4, 4),
        b"x",
    );
    assert_that_only_the_row_explains(row, &on_an_empty_cell_before_text, &[12]);
}

#[test]
fn a_cursor_behind_a_gap_whose_row_comes_back_from_the_history() {
    let stream = then(
        stream_of((6, 4), "\x1B[44m\x1B[Jxy\u{D55C}".as_bytes()),
        (3, 7),
        b"x",
    );
    assert_that_only_the_row_explains(Row::RowsAfterAChangeOfTheSize, &stream, &[13]);
}

#[test]
fn a_cursor_with_a_pending_wrap_whose_row_comes_back_from_the_history() {
    let row = Row::RowsAfterAChangeOfTheSize;
    let behind_the_text = then(
        stream_of((10, 3), b"\x1B[44m\x1B[3;13H\n\x1B[1;9Hxy"),
        (9, 3),
        b"x",
    );
    assert_that_only_the_row_explains(row, &behind_the_text, &[21]);
    let on_an_empty_cell = then(
        then(
            stream_of((2, 1), "\u{D55C}\u{AE00}\u{AC00}\x1B[44m".as_bytes()),
            (6, 7),
            b"\x1B[S",
        ),
        (3, 7),
        b"x",
    );
    assert_that_only_the_row_explains(row, &on_an_empty_cell, &[17]);
}

fn line_above_rows_with_a_background_under_the_alternate_screen(switch: &[u8]) -> Stream {
    let line = "\u{D55C}\x1B[44m\u{D55C}\u{AE00}\u{AC00}\x1B[J\x1B[Se\r".as_bytes();
    stream_of((7, 5), &[line, switch].concat())
}

#[test]
fn a_cursor_whose_row_left_under_the_alternate_screen_comes_back_at_the_switch() {
    let row = Row::RowsAfterAChangeOfTheSize;
    for (switch, switch_back, offset) in [
        (b"\x1B[?1049h".as_slice(), b"\x1B[?1049lx".as_slice(), 33),
        (b"\x1B[?47h", b"\x1B[?47lx", 31),
    ] {
        let under = line_above_rows_with_a_background_under_the_alternate_screen(switch);
        assert_that_the_screens_are_the_same(row, &then(under, (4, 7), switch_back), &[offset]);
    }
}

#[test]
fn a_cursor_saved_before_the_switch_is_restored_where_the_rows_were_placed() {
    let stream = then(
        stream_of((7, 7), b"\x1B[1;5Hxy\n\x1B[44m\x1B7\x1B[S\x1B[?47h"),
        (6, 7),
        b"\x1B[?1049l",
    );
    let row = Row::RowsAfterAChangeOfTheSize;
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset: 25 },
        "{report}"
    );
}

#[test]
fn a_wrap_that_the_comparison_makes_pending_leaves_the_alternate_screen_empty() {
    let output = "abcde\x1B[S\u{D55C}\u{AE00}\u{AC00}\x1B[T";
    let stream = then(stream_of((6, 4), output.as_bytes()), (3, 7), b"\x1B[?47h");
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn a_wrap_that_the_comparison_makes_pending_on_the_alternate_screen_stays_on_it() {
    let output = "\u{754C}\u{9762}xy\x1B[?47h\x1B[J\x1B[T";
    let stream = then(stream_of((6, 2), output.as_bytes()), (2, 4), b"");
    assert_that_only_the_row_explains(Row::ErasureAtAPendingWrap, &stream, &[14]);
}

#[test]
fn a_wrap_that_the_comparison_makes_pending_keeps_the_gap_it_stands_in() {
    for look in ["41", "4;41"] {
        let output = format!(" \x1B[{look}mxyz\n\r\n\u{D55C}\u{AE00}\u{AC00}a\x1B[2T\u{9762}");
        let stream = then(stream_of((3, 7), output.as_bytes()), (12, 1), b"");
        let report = compare(&stream, BYTES_OF_A_PART).unwrap();
        assert_eq!(report.outcome, Outcome::Same, "{look} {report}");
    }
}

#[test]
fn a_gap_that_the_comparison_kept_goes_with_the_narrower_character_that_wraps_behind_it() {
    for look in ["41", "4;41"] {
        for output in ["b", "\rb", "\x1B[4;2H", "\x1B[?7lb", "\u{301}"] {
            let output = format!(" \x1B[{look}mxyz\n\r\n\u{D55C}\u{AE00}\u{AC00}a\x1B[2T{output}");
            let stream = then(stream_of((3, 7), output.as_bytes()), (12, 1), b"");
            let report = compare(&stream, BYTES_OF_A_PART).unwrap();
            assert_eq!(report.outcome, Outcome::Same, "{output:?} {report}");
        }
    }
}

fn saved_cursor_in_a_line_that_ended_at_the_last_size(output: &[u8]) -> Stream {
    then(
        then(stream_of((11, 1), b"\x1B[1;11H"), (4, 1), b"\x1B7\x1B[T"),
        (6, 6),
        output,
    )
}

#[test]
fn a_saved_cursor_in_a_line_that_the_reference_joined() {
    let row = Row::RowWithoutItsContinuation;
    let in_the_joined_line = saved_cursor_in_a_line_that_ended_at_the_last_size(b"\x1B8");
    assert_that_the_comparison_is_left_at(row, &in_the_joined_line, 12);
    let below_the_joined_line = then(
        then(
            stream_of((10, 3), b"\x1B7\x1B[6;12H"),
            (2, 6),
            "\u{754C}\u{9762}y\x1B[2T".as_bytes(),
        ),
        (6, 6),
        b"\x1B8",
    );
    assert_that_the_comparison_is_left_at(row, &below_the_joined_line, 20);
}

#[test]
fn a_difference_is_told_beside_a_saved_cursor_in_a_line_that_the_reference_joined() {
    let stream = saved_cursor_in_a_line_that_ended_at_the_last_size(b"\r\x1B(0_");
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn a_switch_to_the_alternate_screen_in_use_saves_no_cursor() {
    let stream = then(
        stream_of((2, 2), "\x1B[?47h\u{D55C}\x1B7\x1B[2;1H".as_bytes()),
        (2, 1),
        b"\x1B[?1049h\x1B8",
    );
    assert_that_only_the_row_explains(Row::SavedCursorOfTheAlternateScreen, &stream, &[25]);
}

#[test]
fn a_saved_cursor_of_the_alternate_screen_whose_row_left_with_a_cursor_in_the_first_row() {
    let stream = then(
        stream_of((10, 2), b"\x1B[?47h\x1B[2;1Hx\x1B[1;9Hab\x1B7"),
        (2, 1),
        b"\x1B8",
    );
    assert_that_only_the_row_explains(Row::SavedCursorOfTheAlternateScreen, &stream, &[23]);
}

#[test]
fn a_difference_is_told_after_a_cursor_whose_row_left_was_followed() {
    let that_came_back = then(
        stream_of((3, 2), b"\r\nabcdefghi\x1B[1;1H"),
        (4, 4),
        b"\r\x1B(0_",
    );
    let that_was_restored = then(
        stream_of((2, 2), "\x1B[?47h\u{D55C}\x1B7\x1B[2;1H".as_bytes()),
        (2, 1),
        b"\x1B[?1049h\x1B8\x1B(0_",
    );
    for stream in [that_came_back, that_was_restored] {
        assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
    }
}

#[test]
fn an_empty_cell_that_the_comparison_wrote_and_that_belongs_to_no_line() {
    let stream = then(
        then(
            stream_of((5, 2), b"\x1B[2;5Hx"),
            (4, 3),
            b"\x1B[1;1Hx\n\x1B[X\x1B[P",
        ),
        (2, 3),
        b"",
    );
    assert_that_the_screens_are_the_same(Row::ErasureInsideARowThatGoesOn, &stream, &[15]);
}

#[test]
fn an_empty_cell_with_a_look_that_the_comparison_wrote_and_that_belongs_to_no_line() {
    let output = "\x1B[1mabcd\u{231A}\u{FE0E}\x1B[H\x1B[X\x1B[4P\x1B[3;1H";
    let stream = then(stream_of((5, 3), output.as_bytes()), (4, 3), b"");
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(report.outcome, Outcome::Same, "{report}");
}

#[test]
fn an_empty_cell_that_belongs_to_its_line_is_kept() {
    let with_a_background = "\x1B[40;1mx\u{754C}\u{9762}\x1B[Dx";
    let that_goes_on = "\x1B[4:1m\x1B[1;2H\u{1F9D1}\x1B[P\u{1F1F7}";
    let before_a_change_of_the_rows_alone = "\x1B[1;3H\x1B[1m\u{1112}\x1B7\x1B[1;1H\x1B[P";
    for (stream, size) in [
        (stream_of((4, 2), with_a_background.as_bytes()), (5, 2)),
        (stream_of((2, 2), that_goes_on.as_bytes()), (3, 1)),
        (
            stream_of((3, 2), before_a_change_of_the_rows_alone.as_bytes()),
            (3, 3),
        ),
    ] {
        let report = compare(&then(stream, size, b""), BYTES_OF_A_PART).unwrap();
        assert_eq!(report.outcome, Outcome::Same, "{report}");
    }
}

fn emptied_row_with_the_look_of_a_gap(end: &[u8]) -> Stream {
    let output = "\x1B[1m\x1B[1;9H\u{D55C}\x1B[1;1H\x1B[8P".as_bytes();
    stream_of((9, 2), &[output, end].concat())
}

#[test]
fn a_look_that_the_comparison_gave_to_an_empty_cell_that_belongs_to_no_line() {
    let row = Row::LookOfAGapWhoseRowEnds;
    let on_the_screen = then(
        emptied_row_with_the_look_of_a_gap(b"\x1B[2;1H"),
        (8, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &on_the_screen, &[19]);
    let before_a_saved_cursor = then(
        emptied_row_with_the_look_of_a_gap(b"\x1B[1;2H\x1B7\x1B[2;1H"),
        (8, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &before_a_saved_cursor, &[19]);
    let before_the_cursor = then(
        emptied_row_with_the_look_of_a_gap(b"\x1B[1;2H"),
        (8, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &before_the_cursor, &[19]);
    let above_a_cursor_with_a_pending_wrap = then(
        emptied_row_with_the_look_of_a_gap(b"\x1B[2;1Hxxxxxxxxx"),
        (10, 2),
        b"",
    );
    assert_that_only_the_row_explains(row, &above_a_cursor_with_a_pending_wrap, &[19]);
    let in_the_history = then(
        emptied_row_with_the_look_of_a_gap(b"\x1B[S\x1B[2;1H"),
        (2, 3),
        b"",
    );
    assert_that_the_screens_are_the_same(row, &in_the_history, &[19]);
}

fn row_that_holds_the_look_of_an_empty_cell_alone(end: &[u8]) -> Stream {
    let output = "\x1B[1mx\u{231A}\u{FE0E}\x1B[m\x1B[1;1H\x1B[2P".as_bytes();
    stream_of((9, 2), &[output, end].concat())
}

#[test]
fn a_look_of_an_empty_cell_that_belongs_to_no_line() {
    let row = Row::LookOfAnEmptyCellOfNoLine;
    for (end, size, offset) in [
        (b"\x1B[2;1H".as_slice(), (8, 2), 30),
        (b"\x1B[2;9Hx", (3, 6), 31),
        (b"\x1B[2;1H\n", (8, 3), 31),
    ] {
        let stream = then(
            row_that_holds_the_look_of_an_empty_cell_alone(end),
            size,
            b"",
        );
        assert_that_only_the_row_explains(row, &stream, &[offset]);
    }
}

#[test]
fn a_look_of_an_empty_cell_that_belongs_to_no_line_and_comes_back_later() {
    let row = Row::LookOfAnEmptyCellOfNoLine;
    let from_the_history = then(
        then(
            row_that_holds_the_look_of_an_empty_cell_alone(b"\n\n"),
            (8, 2),
            b"",
        ),
        (8, 4),
        b"",
    );
    assert_that_only_the_row_explains(row, &from_the_history, &[26]);
    let from_under_the_alternate_screen = then(
        row_that_holds_the_look_of_an_empty_cell_alone(b"\nx\x1B[?47h"),
        (2, 2),
        b"\x1B[?47l",
    );
    assert_that_only_the_row_explains(row, &from_under_the_alternate_screen, &[32]);
    let with_the_cursor_of_the_alternate_screen_behind_it = then(
        row_that_holds_the_look_of_an_empty_cell_alone(b"\nx\x1B[?47h"),
        (8, 2),
        b"\x1B[1;8H\x1B[?47l",
    );
    assert_that_only_the_row_explains(
        row,
        &with_the_cursor_of_the_alternate_screen_behind_it,
        &[38],
    );
    let with_other_rows = then(
        row_that_holds_the_look_of_an_empty_cell_alone(b"\n\nx\x1B[1;1H"),
        (8, 3),
        b"",
    );
    assert_that_the_screens_are_the_same(row, &with_other_rows, &[33]);
}

#[test]
fn an_empty_cell_is_looked_for_where_the_rows_of_both_stand_in_the_same_place() {
    let output = "xx\u{231A}\x1B[S\r\x1B[S\x1B[1mx\u{231A}\u{FE0E}\r\x1B[2P\x1B[S\x1B[1;1H";
    let below_other_empty_rows = then(stream_of((3, 2), output.as_bytes()), (2, 3), b"");
    let output = "\x1B[S\x1B[1mx\u{231A}\u{FE0E}\x1B[?47h";
    let below_text = then(stream_of((2, 3), output.as_bytes()), (4, 2), b"\x1B[?47l");
    for stream in [below_other_empty_rows, below_text] {
        let report = compare(&stream, BYTES_OF_A_PART).unwrap();
        assert_eq!(report.outcome, Outcome::Same, "{report}");
    }
}

#[test]
fn a_look_of_an_empty_cell_at_a_change_of_the_rows_alone_needs_no_row() {
    let stream = row_that_holds_the_look_of_an_empty_cell_alone(b"\x1B[2;1H");
    assert_that_no_row_is_needed(&then(stream, (9, 3), b""));
}

#[test]
fn a_difference_is_told_beside_a_look_of_an_empty_cell_that_belongs_to_no_line() {
    let stream = then(
        row_that_holds_the_look_of_an_empty_cell_alone(b"\x1B[2;1H"),
        (8, 2),
        b"\x1B(0_",
    );
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn a_look_of_an_empty_cell_that_the_comparison_wrote_and_that_came_back_from_the_history() {
    let output = "\x1B[4h\x1B[1m\u{231A}\u{FE0E}\u{231A}\u{FE0E}\x1B[1;5Hx";
    let ends_the_row_of_empty_cells = b"\x1B[1;1H\x1B[P\x1B[3;1Hxxxxx";
    let stream = then(
        then(
            stream_of((5, 3), output.as_bytes()),
            (2, 3),
            ends_the_row_of_empty_cells,
        ),
        (3, 3),
        b"",
    );
    assert_that_the_screens_are_the_same(Row::LookOfAnEmptyCellOfNoLine, &stream, &[]);
}

#[test]
fn rows_with_a_background_alone_that_leave_in_the_reference() {
    let stream = then(stream_of((3, 2), b"\x1B[44m\x1B[J\x1B[1;3H"), (2, 2), b"");
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 14);
    let of_two_colors = then(
        stream_of((6, 2), b"\x1B[41m\x1B[L\x1B[44m\x1B[T"),
        (5, 2),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &of_two_colors, 16);
}

#[test]
fn a_cursor_with_a_pending_wrap_whose_row_leaves_among_rows_with_a_background_alone() {
    let output = "\u{D55C}\u{AE00}\u{AC00}\x1B[44m\x1B[T\x1B[J";
    let stream = then(stream_of((6, 6), output.as_bytes()), (4, 6), b"");
    assert_that_the_comparison_is_left_at(Row::RowsAfterAChangeOfTheSize, &stream, 20);
}

fn gap_before_a_narrower_character_that_comes_back(first_line: &[u8]) -> Stream {
    let line = "\x1B[31mabcde\u{D55C}\x1B[H".as_bytes();
    then(
        then(
            stream_of((5, 1), &[first_line, line].concat()),
            (6, 1),
            b"x",
        ),
        (6, 3),
        b"",
    )
}

#[test]
fn the_look_of_a_gap_before_a_narrower_character_that_comes_back_from_the_history() {
    let stream = gap_before_a_narrower_character_that_comes_back(b"");
    assert_that_the_comparison_is_left_at(Row::LookOfAGapAtAChangeOfTheSize, &stream, 17);
}

fn gap_of_the_history_whose_row_ended(columns: u16, row: &str) -> Stream {
    then(
        stream_of((columns, 1), format!("{row}\x1B[44m\u{D55C}").as_bytes()),
        (columns - 1, 1),
        b"\x1B[T",
    )
}

#[test]
fn the_look_of_a_gap_that_comes_back_from_the_history_in_a_row_without_text() {
    let stream = then(gap_of_the_history_whose_row_ended(3, "\x1B[C"), (3, 2), b"");
    assert_that_the_comparison_is_left_at(Row::LookOfAGapAtAChangeOfTheSize, &stream, 14);
}

#[test]
fn a_gap_with_a_background_that_comes_back_from_the_history_in_a_row_of_its_own() {
    let stream = then(gap_of_the_history_whose_row_ended(5, "abc"), (3, 4), b"");
    assert_that_the_comparison_is_left_at(Row::LookOfAGapAtAChangeOfTheSize, &stream, 14);
}

#[test]
fn the_look_of_a_gap_that_comes_back_beside_a_line_that_the_reference_joined() {
    let output = "\x1B[31m\x1B[24b\x1B[1J\x1B[23b\x1B[0;1H\x1B[1X\x1B[3M\x1B[4;1H";
    let stream = then(
        then(
            stream_of((2, 1), "\u{AE00}".as_bytes()),
            (23, 2),
            output.as_bytes(),
        ),
        (23, 4),
        b"",
    );
    assert_that_the_comparison_is_left_at(Row::LookOfAGapAtAChangeOfTheSize, &stream, 42);
}

#[test]
fn a_difference_in_the_look_of_a_gap_is_told_between_two_changes_of_the_size() {
    let after_a_gap_of_the_history_whose_row_ended = then(
        stream_of((5, 2), "abc\x1B[44m\u{D55C}\r\nx".as_bytes()),
        (4, 2),
        "\x1B[T\x1B[m\x1B[2J\x1B[H\x1B[1mabc\u{D55C}\x1B[H\x1B[P".as_bytes(),
    );
    assert_that_a_difference_is_told(&report_without(
        Row::LookOfAGapWhoseRowEnds,
        &after_a_gap_of_the_history_whose_row_ended,
    ));
}

#[test]
fn a_gap_that_comes_back_leaves_the_row_of_the_rows_that_were_placed_before_it() {
    let row = Row::RowsAfterAChangeOfTheSize;
    let stream = then(gap_of_the_history_whose_row_ended(5, "abc"), (3, 3), b"");
    let report = compare(&stream, BYTES_OF_A_PART).unwrap();
    assert_eq!(
        report.outcome,
        Outcome::LeftAtARowOfTheTable { row, offset: 14 },
        "{report}"
    );
}

#[test]
fn the_look_of_a_gap_that_comes_back_from_the_history_under_the_alternate_screen() {
    let under_the_alternate_screen =
        with_further_output(gap_of_the_history_whose_row_ended(3, "a"), b"\x1B[?47h");
    let stream = then(under_the_alternate_screen, (3, 2), b"\x1B[?47l");
    assert_that_the_comparison_is_left_at(Row::LookOfAGapAtAChangeOfTheSize, &stream, 18);
}

#[test]
fn a_difference_that_comes_back_with_a_gap_before_a_narrower_character_is_told() {
    let stream = gap_before_a_narrower_character_that_comes_back(b"\x1B(0_\x1B(B\r\n");
    assert_that_a_difference_is_told(&report_without(Row::BlankOfLineDrawing, &stream));
}

#[test]
fn the_end_of_a_command() {
    let row = Row::EndOfACommand;
    let start = b"\x1B]133;C\x1B\\";
    let left_a_mode = [start, b"\x1B[?2004h\x1B]133;D\x1B\\".as_slice()].concat();
    assert_that_only_the_row_explains(row, &stream_of((9, 3), &left_a_mode), &[17]);
    let left_the_keyboard = [start, b"\x1B[>1u\x1B]133;A\x1B\\".as_slice()].concat();
    assert_that_only_the_row_explains(row, &stream_of((9, 3), &left_the_keyboard), &[14]);
    let left_the_screen = [start, b"\x1B[?1049hx\x1B]133;D\x1B\\".as_slice()].concat();
    assert_that_only_the_row_explains(row, &stream_of((9, 3), &left_the_screen), &[18]);
}
