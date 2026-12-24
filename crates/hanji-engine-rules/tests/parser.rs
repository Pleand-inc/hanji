#![cfg(test)]

use hanji_engine_rules::{Action, Class, State, action_of, class_of, next_state};

const STATES: [State; 12] = [
    State::Text,
    State::Escape,
    State::EscapeIntermediate,
    State::ControlSequence,
    State::ControlParameters,
    State::ControlIntermediate,
    State::ControlIgnored,
    State::Osc,
    State::OscEscape,
    State::Dcs,
    State::DcsEscape,
    State::IgnoredString,
];

const ESC: u8 = 0x1B;
const BEL: u8 = 0x07;
const CAN: u8 = 0x18;
const SUB: u8 = 0x1A;
const LINE_FEED: u8 = 0x0A;
const NUL: u8 = 0x00;
const DEL: u8 = 0x7F;
const LAST_OF_HAN_IN_UTF_8: u8 = 0x9C;

fn place_in_the_list(state: State) -> usize {
    match state {
        State::Text => 0,
        State::Escape => 1,
        State::EscapeIntermediate => 2,
        State::ControlSequence => 3,
        State::ControlParameters => 4,
        State::ControlIntermediate => 5,
        State::ControlIgnored => 6,
        State::Osc => 7,
        State::OscEscape => 8,
        State::Dcs => 9,
        State::DcsEscape => 10,
        State::IgnoredString => 11,
    }
}

fn is_inside_a_string(state: State) -> bool {
    matches!(state, State::Osc | State::Dcs | State::IgnoredString)
}

fn begins_a_sequence(state: State) -> bool {
    matches!(state, State::Escape | State::OscEscape | State::DcsEscape)
}

fn after(bytes: &[u8]) -> (Vec<Action>, State) {
    let mut state = State::Text;
    let mut actions = Vec::new();
    for byte in bytes {
        let class = class_of(*byte);
        actions.push(action_of(state, class));
        state = next_state(state, class);
    }
    (actions, state)
}

fn after_from(start: &[u8], rest: &[u8]) -> (Vec<Action>, State) {
    let (actions, state) = after(&[start, rest].concat());
    (actions[start.len()..].to_vec(), state)
}

fn classes_of(first: u8, last: u8) -> Vec<Class> {
    (first..=last).map(class_of).collect()
}

fn assert_each_is(first: u8, last: u8, class: Class) {
    for found in classes_of(first, last) {
        assert_eq!(found, class, "between {first:#04X} and {last:#04X}");
    }
}

#[test]
fn the_list_of_the_tests_holds_every_state() {
    for (place, state) in STATES.iter().enumerate() {
        assert_eq!(place_in_the_list(*state), place);
    }
}

#[test]
fn escape_begins_a_sequence_from_every_state() {
    for state in STATES {
        let next = next_state(state, class_of(ESC));
        assert!(begins_a_sequence(next), "from {state:?} to {next:?}");
        assert_eq!(
            action_of(state, class_of(ESC)),
            Action::BeginEscape,
            "from {state:?}"
        );
    }
}

#[test]
fn can_and_sub_lead_to_text_from_every_state_and_show_nothing() {
    for state in STATES {
        for byte in [CAN, SUB] {
            assert_eq!(
                next_state(state, class_of(byte)),
                State::Text,
                "from {state:?}"
            );
            assert_eq!(
                action_of(state, class_of(byte)),
                Action::Nothing,
                "from {state:?}"
            );
        }
    }
}

#[test]
fn outside_a_string_a_byte_from_80_on_is_text() {
    for state in STATES {
        for byte in 0x80..=0xFF_u8 {
            let class = class_of(byte);
            if is_inside_a_string(state) {
                assert_eq!(next_state(state, class), state, "{byte:#04X} in {state:?}");
            } else {
                assert_eq!(
                    next_state(state, class),
                    State::Text,
                    "{byte:#04X} in {state:?}"
                );
                assert_eq!(
                    action_of(state, class),
                    Action::Print,
                    "{byte:#04X} in {state:?}"
                );
            }
        }
    }
}

#[test]
fn a_string_takes_effect_at_the_step_of_its_end_alone() {
    for state in STATES {
        for byte in 0..=u8::MAX {
            let action = action_of(state, class_of(byte));
            let ends_an_osc = (state == State::Osc && byte == BEL)
                || (state == State::OscEscape && byte == b'\\');
            let ends_a_dcs = state == State::DcsEscape && byte == b'\\';
            assert_eq!(
                action == Action::EndOsc,
                ends_an_osc,
                "{byte:#04X} in {state:?}"
            );
            assert_eq!(
                action == Action::EndDcs,
                ends_a_dcs,
                "{byte:#04X} in {state:?}"
            );
        }
    }
}

#[test]
fn nul_and_7f_change_no_state_and_do_nothing() {
    for state in STATES {
        for byte in [NUL, DEL] {
            assert_eq!(next_state(state, class_of(byte)), state);
            assert_eq!(action_of(state, class_of(byte)), Action::Nothing);
        }
    }
}

#[test]
fn each_byte_has_the_class_of_its_place_in_the_code() {
    assert_each_is(0x01, 0x06, Class::ControlByte);
    assert_each_is(0x08, 0x17, Class::ControlByte);
    assert_each_is(0x19, 0x19, Class::ControlByte);
    assert_each_is(0x1C, 0x1F, Class::ControlByte);
    assert_each_is(BEL, BEL, Class::Bell);
    assert_each_is(0x20, 0x2F, Class::Intermediate);
    assert_each_is(0x30, 0x3B, Class::Parameter);
    assert_each_is(0x3C, 0x3F, Class::Mark);
    assert_each_is(0x40, 0x4F, Class::Final);
    assert_each_is(0x51, 0x57, Class::Final);
    assert_each_is(0x59, 0x5A, Class::Final);
    assert_each_is(0x60, 0x7E, Class::Final);
    assert_each_is(0x80, 0xFF, Class::High);
    assert_eq!(class_of(b'P'), Class::OpensDcs);
    assert_eq!(class_of(b'['), Class::OpensControl);
    assert_eq!(class_of(b'\\'), Class::Backslash);
    assert_eq!(class_of(b']'), Class::OpensOsc);
    assert_eq!(classes_of(b'X', b'X'), [Class::OpensIgnored]);
    assert_eq!(
        classes_of(b'^', b'_'),
        [Class::OpensIgnored, Class::OpensIgnored]
    );
    assert_eq!(classes_of(NUL, NUL), [Class::Dropped]);
    assert_eq!(classes_of(DEL, DEL), [Class::Dropped]);
    assert_eq!(
        classes_of(CAN, SUB),
        [Class::Cancel, Class::ControlByte, Class::Cancel]
    );
    assert_eq!(class_of(ESC), Class::Escape);
}

#[test]
fn text_is_printed_and_a_control_byte_is_carried_out() {
    let (actions, state) = after(b"a ;?[]P_\\\n\x07");
    assert_eq!(actions[..9], [Action::Print; 9]);
    assert_eq!(actions[9..], [Action::Execute, Action::Execute]);
    assert_eq!(state, State::Text);
}

#[test]
fn an_escape_sequence_ends_with_its_first_byte_from_30_on() {
    for last in *b"7=c" {
        let (actions, state) = after(&[ESC, last]);
        assert_eq!(actions, [Action::BeginEscape, Action::DispatchEscape]);
        assert_eq!(state, State::Text);
    }
}

#[test]
fn an_escape_and_a_backslash_alone_do_nothing() {
    let (actions, state) = after(&[ESC, b'\\']);
    assert_eq!(actions, [Action::BeginEscape, Action::Nothing]);
    assert_eq!(state, State::Text);
}

#[test]
fn intermediate_bytes_of_an_escape_sequence_are_collected_up_to_its_last_byte() {
    for last in *b"8?B[]P_\\" {
        let (actions, state) = after(&[ESC, b'(', b'#', last]);
        assert_eq!(
            actions,
            [
                Action::BeginEscape,
                Action::Collect,
                Action::Collect,
                Action::DispatchEscape
            ]
        );
        assert_eq!(state, State::Text);
    }
}

#[test]
fn a_control_byte_inside_an_escape_sequence_is_carried_out_and_the_sequence_goes_on() {
    let (actions, state) = after(&[ESC, LINE_FEED, BEL, b'(', LINE_FEED, BEL, b'B']);
    assert_eq!(
        actions,
        [
            Action::BeginEscape,
            Action::Execute,
            Action::Execute,
            Action::Collect,
            Action::Execute,
            Action::Execute,
            Action::DispatchEscape
        ]
    );
    assert_eq!(state, State::Text);
}

#[test]
fn an_escape_inside_an_escape_sequence_begins_another() {
    assert_eq!(after(&[ESC, ESC]).1, State::Escape);
    assert_eq!(after(&[ESC, b'(', ESC]).1, State::Escape);
}

#[test]
fn a_control_sequence_gives_its_mark_its_parameters_its_intermediate_bytes_and_its_end() {
    let (actions, state) = after(&[ESC, b'[', b'?', b'2', b';', b':', b' ', b'$', b'h']);
    assert_eq!(
        actions,
        [
            Action::BeginEscape,
            Action::BeginControl,
            Action::Mark,
            Action::Parameter,
            Action::Parameter,
            Action::Parameter,
            Action::Collect,
            Action::Collect,
            Action::DispatchControl
        ]
    );
    assert_eq!(state, State::Text);
}

#[test]
fn a_control_sequence_ends_at_each_byte_from_40_to_7e() {
    for opening in [&b"\x1B["[..], &b"\x1B[1"[..], &b"\x1B[ "[..]] {
        for last in *b"@[]PX^_\\~" {
            let (actions, state) = after_from(opening, &[last]);
            assert_eq!(
                actions,
                [Action::DispatchControl],
                "{opening:?} then {last:#04X}"
            );
            assert_eq!(state, State::Text);
        }
    }
}

#[test]
fn a_control_sequence_begins_with_a_parameter_or_an_intermediate_byte_as_well() {
    assert_eq!(after_from(b"\x1B[", b"1").0, [Action::Parameter]);
    assert_eq!(
        after_from(b"\x1B[", b" m").0,
        [Action::Collect, Action::DispatchControl]
    );
}

#[test]
fn a_mark_that_is_not_first_makes_the_control_sequence_ignored() {
    let (actions, state) = after_from(b"\x1B[", b"1?");
    assert_eq!(actions, [Action::Parameter, Action::Nothing]);
    assert_eq!(state, State::ControlIgnored);
    assert_eq!(
        after_from(b"\x1B[", b" ?"),
        (
            vec![Action::Collect, Action::Nothing],
            State::ControlIgnored
        )
    );
}

#[test]
fn a_parameter_after_an_intermediate_byte_makes_the_control_sequence_ignored() {
    let (actions, state) = after_from(b"\x1B[", b" 1");
    assert_eq!(actions, [Action::Collect, Action::Nothing]);
    assert_eq!(state, State::ControlIgnored);
}

#[test]
fn an_ignored_control_sequence_is_read_to_its_end_and_does_nothing() {
    for last in *b"@[]PX^_\\~" {
        let (actions, state) = after_from(b"\x1B[1?", &[b'2', b'?', b' ', last]);
        assert_eq!(actions, [Action::Nothing; 4]);
        assert_eq!(state, State::Text);
    }
}

#[test]
fn a_control_byte_inside_a_control_sequence_is_carried_out_and_the_sequence_goes_on() {
    for opening in [
        &b"\x1B["[..],
        &b"\x1B[1"[..],
        &b"\x1B[ "[..],
        &b"\x1B[1?"[..],
    ] {
        let before = after(opening).1;
        let (actions, state) = after_from(opening, &[LINE_FEED, BEL]);
        assert_eq!(actions, [Action::Execute, Action::Execute], "{opening:?}");
        assert_eq!(state, before);
    }
}

#[test]
fn an_escape_inside_a_control_sequence_begins_another() {
    for opening in [
        &b"\x1B["[..],
        &b"\x1B[1"[..],
        &b"\x1B[ "[..],
        &b"\x1B[1?"[..],
    ] {
        assert_eq!(after_from(opening, &[ESC]).1, State::Escape, "{opening:?}");
    }
}

#[test]
fn an_osc_keeps_its_bytes_and_ends_with_bel() {
    let (actions, state) = after(&[
        ESC,
        b']',
        b'2',
        b';',
        b'?',
        b' ',
        b'[',
        b']',
        b'P',
        b'_',
        b'\\',
        b't',
        LAST_OF_HAN_IN_UTF_8,
        BEL,
    ]);
    assert_eq!(actions[..2], [Action::BeginEscape, Action::BeginString]);
    assert_eq!(actions[2..13], [Action::Put; 11]);
    assert_eq!(actions[13], Action::EndOsc);
    assert_eq!(state, State::Text);
}

#[test]
fn an_osc_ends_with_escape_and_backslash() {
    let (actions, state) = after_from(b"\x1B]t", &[ESC, b'\\']);
    assert_eq!(actions, [Action::BeginEscape, Action::EndOsc]);
    assert_eq!(state, State::Text);
}

#[test]
fn a_dropped_byte_between_the_escape_and_the_backslash_still_ends_the_string() {
    assert_eq!(
        after_from(b"\x1B]t", &[ESC, NUL, b'\\']).0[2],
        Action::EndOsc
    );
    assert_eq!(
        after_from(b"\x1BPt", &[ESC, DEL, b'\\']).0[2],
        Action::EndDcs
    );
}

#[test]
fn another_sequence_inside_a_string_begins_and_the_string_does_not_end() {
    for opening in [&b"\x1B]t"[..], &b"\x1BPt"[..]] {
        let (actions, state) = after_from(opening, &[ESC, b'[', b'1', b'm']);
        assert_eq!(
            actions,
            [
                Action::BeginEscape,
                Action::BeginControl,
                Action::Parameter,
                Action::DispatchControl
            ]
        );
        assert_eq!(state, State::Text);
    }
}

#[test]
fn a_control_byte_or_a_second_escape_after_the_escape_of_a_string_cuts_the_string_off() {
    for opening in [&b"\x1B]t"[..], &b"\x1BPt"[..]] {
        for between in [LINE_FEED, BEL, ESC] {
            let (actions, state) = after_from(opening, &[ESC, between, b'\\']);
            assert_eq!(
                actions[2],
                Action::Nothing,
                "{opening:?} with {between:#04X}"
            );
            assert_eq!(state, State::Text);
        }
    }
}

#[test]
fn a_control_byte_inside_an_osc_does_nothing_and_the_osc_goes_on() {
    let (actions, state) = after_from(b"\x1B]t", &[LINE_FEED]);
    assert_eq!(actions, [Action::Nothing]);
    assert_eq!(state, State::Osc);
}

#[test]
fn a_dcs_keeps_its_bytes_and_ends_with_escape_and_backslash_alone() {
    let (actions, state) = after(&[
        ESC,
        b'P',
        b'$',
        b'1',
        b'?',
        b'[',
        b']',
        b'P',
        b'_',
        b'\\',
        b'q',
        LAST_OF_HAN_IN_UTF_8,
        LINE_FEED,
        BEL,
        ESC,
        b'\\',
    ]);
    assert_eq!(actions[..2], [Action::BeginEscape, Action::BeginString]);
    assert_eq!(actions[2..12], [Action::Put; 10]);
    assert_eq!(
        actions[12..],
        [
            Action::Nothing,
            Action::Nothing,
            Action::BeginEscape,
            Action::EndDcs
        ]
    );
    assert_eq!(state, State::Text);
    assert_eq!(after(&[ESC, b'P', BEL]).1, State::Dcs);
}

#[test]
fn a_string_of_another_kind_is_read_to_its_end_and_nothing_of_it_is_kept() {
    for opening in *b"_^X" {
        let (actions, state) = after(&[
            ESC,
            opening,
            b'a',
            b' ',
            b'1',
            b'?',
            b'[',
            b']',
            b'P',
            b'_',
            LAST_OF_HAN_IN_UTF_8,
            LINE_FEED,
            BEL,
        ]);
        assert_eq!(actions[1..], [Action::Nothing; 12]);
        assert_eq!(state, State::IgnoredString);
        let (ending, text) = after_from(&[ESC, opening, b'a'], &[ESC, b'\\', b'x']);
        assert_eq!(
            ending,
            [Action::BeginEscape, Action::Nothing, Action::Print]
        );
        assert_eq!(text, State::Text);
    }
}
