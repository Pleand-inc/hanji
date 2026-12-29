use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::fault::Fault;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::shape::{Point, Size};
use hanji_configuration::pipe::told::{
    Allowed, Answer, Appearance, Button, Clipboard, Key, KeyPhase, KeysNotTaken, Letters, Metrics,
    Modifier, ModifierKey, Modifiers, Mouse, MousePhase, Told, Wheel, WheelUnit, WindowState,
};

const TWO: [u8; 4] = [0, 0, 0, 0x40];
const HALF: [u8; 4] = [0, 0, 0, 0x3F];
const HANGUL: [u8; 7] = [3, 0, 0, 0, 0xED, 0x95, 0x9C];
const SEVEN: [u8; 4] = [7, 0, 0, 0];
const PLACE: Point = Point { x: 0.5, y: 2.0 };

fn read(parts: &[&[u8]]) -> Told {
    Told::read(&parts.concat()).unwrap()
}

#[test]
fn the_state_of_the_window_is_read() {
    let state = WindowState {
        size: Size {
            width: 2.0,
            height: 0.5,
        },
        scale: 2.0,
        is_active: true,
        is_visible: false,
        is_moving: true,
        appearance: Appearance::Light,
        milliseconds_of_a_double_click: 500,
    };
    let bytes = [&[1], &TWO[..], &HALF, &TWO, &[1, 0, 1, 0, 0xF4, 1, 0, 0]];
    assert_eq!(read(&bytes), Told::Window(state));
    let dark = [&[1], &TWO[..], &HALF, &TWO, &[1, 0, 1, 1, 0xF4, 1, 0, 0]];
    assert_eq!(
        read(&dark),
        Told::Window(WindowState {
            appearance: Appearance::Dark,
            ..state
        })
    );
}

#[test]
fn a_key_is_read_with_its_letters_in_each_phase() {
    let phases = [
        (1, KeyPhase::Press),
        (2, KeyPhase::Repeat),
        (3, KeyPhase::Release),
    ];
    for (number, phase) in phases {
        let head = [2, number, 8, 0, 0, 0, 4, 0, 0, 0, 0, 0];
        let letters = [
            1, 0, 0, 0, 3, 1, 0, 0, 0, 0x63, 1, 0, 0, 0, 0x43, 1, 0, 0, 0, 0x64,
        ];
        let key = Key {
            phase,
            code: 8,
            modifiers: Modifiers(0x4_0000),
            text: String::new(),
            letters: Letters {
                given: "\u{3}".to_owned(),
                without_modifiers: "c".to_owned(),
                with_shift: "C".to_owned(),
                with_command: "d".to_owned(),
            },
        };
        assert_eq!(read(&[&head, &letters]), Told::Key(key));
    }
}

#[test]
fn each_modifier_has_its_bit() {
    let bits = [
        (Modifier::CapsLock, 0x1_0000),
        (Modifier::Shift, 0x2_0000),
        (Modifier::Control, 0x4_0000),
        (Modifier::Option, 0x8_0000),
        (Modifier::Command, 0x10_0000),
        (Modifier::Keypad, 0x20_0000),
        (Modifier::FunctionKey, 0x80_0000),
    ];
    for (modifier, bit) in bits {
        assert!(Modifiers(bit).hold(modifier));
        assert!(!Modifiers(!bit).hold(modifier));
    }
}

#[test]
fn an_event_of_the_mouse_is_read_in_each_phase_and_for_each_button() {
    let phases = [
        (1, MousePhase::Press),
        (2, MousePhase::Release),
        (3, MousePhase::Drag),
        (4, MousePhase::Motion),
        (5, MousePhase::PressThatActivates),
    ];
    let buttons = [
        (0, Button::Left),
        (1, Button::Right),
        (2, Button::Middle),
        (3, Button::Other(3)),
        (4, Button::Other(4)),
    ];
    for ((phase, expected_phase), (button, expected_button)) in phases.into_iter().zip(buttons) {
        let head = [6, phase, button, 2, 0, 0, 0, 0];
        let time = [2, 1, 0, 0, 0, 0, 0, 0];
        let mouse = Mouse {
            phase: expected_phase,
            button: expected_button,
            clicks: 2,
            modifiers: Modifiers(0),
            point: PLACE,
            milliseconds: 258,
        };
        assert_eq!(read(&[&head, &HALF, &TWO, &time]), Told::Mouse(mouse));
    }
}

#[test]
fn a_turn_of_the_wheel_is_read_in_points_and_in_lines() {
    for (flag, unit) in [(1, WheelUnit::Points), (0, WheelUnit::Lines)] {
        let bytes = [&[7], &HALF[..], &TWO, &[0; 4], &TWO, &HALF, &[flag]];
        let wheel = Wheel {
            point: PLACE,
            modifiers: Modifiers(0),
            right: 2.0,
            down: 0.5,
            unit,
        };
        assert_eq!(read(&bytes), Told::Wheel(wheel));
    }
}

#[test]
fn the_metrics_are_read() {
    let bytes = [
        &[12],
        &SEVEN[..],
        &TWO,
        &HALF,
        &[4, 0, 1, 0],
        &TWO,
        &HALF,
        &[1, 0],
        &HANGUL,
    ];
    let metrics = Metrics {
        number: 7,
        cell: Size {
            width: 2.0,
            height: 0.5,
        },
        width_in_pixels: 4,
        height_in_pixels: 1,
        line_of_macos: 2.0,
        line_of_the_terminal: 0.5,
        families_in_use: vec!["한".to_owned()],
    };
    assert_eq!(read(&bytes), Told::Metrics(metrics));
}

#[test]
fn what_the_clipboard_holds_is_read() {
    let answers: [(&[&[u8]], Clipboard); 4] = [
        (&[&[0]], Clipboard::NeitherTextNorFiles),
        (&[&[1], &HANGUL], Clipboard::Text("한".to_owned())),
        (
            &[&[2, 1, 0], &HANGUL],
            Clipboard::Files(vec!["한".to_owned()]),
        ),
        (&[&[3]], Clipboard::MoreThanAskedFor),
    ];
    for (bytes, holds) in answers {
        let body = bytes.concat();
        assert_eq!(
            read(&[&[10], &SEVEN, &body]),
            Told::Clipboard { question: 7, holds }
        );
    }
}

#[test]
fn the_short_messages_are_read() {
    let done = Answer {
        number: 7,
        is_done: true,
    };
    let modifier_key = ModifierKey {
        code: 0x38,
        modifiers_after_it: Modifiers(0x2_0002),
    };
    let messages: [(&[&[u8]], Told); 19] = [
        (
            &[&[3, 0x38, 0, 2, 0, 2, 0]],
            Told::ModifierKey(modifier_key),
        ),
        (&[&[4], &HANGUL], Told::Text("한".to_owned())),
        (&[&[5], &HANGUL], Told::Composition("한".to_owned())),
        (&[&[8]], Told::ThePointerLeft),
        (&[&[9], &SEVEN], Told::Chosen(7)),
        (&[&[11], &SEVEN, &[1]], Told::Drawn(done)),
        (
            &[&[13, 1]],
            Told::StartedAgain {
                with_the_default_configuration: true,
            },
        ),
        (&[&[14], &SEVEN], Told::Pressed(7)),
        (&[&[15], &SEVEN, &[1]], Told::Opened(done)),
        (&[&[16], &SEVEN, &[1]], Told::ClipboardWritten(done)),
        (
            &[&[16], &SEVEN, &[0]],
            Told::ClipboardWritten(Answer {
                is_done: false,
                ..done
            }),
        ),
        (&[&[17]], Told::TheWindowWasClosed),
        (
            &[&[18], &SEVEN, &[1, 2, 0, 0, 0]],
            Told::TheMenuEnded {
                number: 7,
                chosen_line: Some(2),
            },
        ),
        (
            &[&[18], &SEVEN, &[0]],
            Told::TheMenuEnded {
                number: 7,
                chosen_line: None,
            },
        ),
        (
            &[&[19], &SEVEN, &[1], &HANGUL],
            Told::TheFolderPanelEnded {
                number: 7,
                folder: Some("한".to_owned()),
            },
        ),
        (
            &[&[19], &SEVEN, &[0]],
            Told::TheFolderPanelEnded {
                number: 7,
                folder: None,
            },
        ),
        (&[&[20], &SEVEN], Told::AskedForTheMenuOf(7)),
        (&[&[22], &SEVEN], Told::TheNotificationWasClicked(7)),
        (&[&[23], &SEVEN, &[1]], Told::TheNotificationWasGiven(done)),
    ];
    for (bytes, told) in messages {
        assert_eq!(read(bytes), told);
    }
}

#[test]
fn what_macos_allows_is_read() {
    for (number, allowed) in [
        (0, Allowed::NotDecided),
        (1, Allowed::Nothing),
        (2, Allowed::Notifications),
        (3, Allowed::NotificationsAndMarks),
    ] {
        assert_eq!(read(&[&[21, number]]), Told::WhatMacosAllows(allowed));
    }
}

#[test]
fn the_configuration_of_the_other_window_is_read() {
    for (number, configuration) in [
        (1, ConfigurationOfAWindow::ReadsTheFilesAgain),
        (2, ConfigurationOfAWindow::IsTheDefault),
        (3, ConfigurationOfAWindow::IsThatOfTheFiles),
    ] {
        assert_eq!(
            read(&[&[25, number]]),
            Told::OfTheOtherWindow(configuration)
        );
    }
}

#[test]
fn the_keys_that_were_not_taken_are_read() {
    let told = read(&[&[26, 1, 0], &HANGUL, &[2, 0], &HANGUL, &[0, 0, 0, 0]]);
    let hangul = || "한".to_owned();
    assert_eq!(
        told,
        Told::TheKeysNotTaken(KeysNotTaken {
            of_other_programs: vec![hangul()],
            without_use: vec![hangul(), String::new()],
        })
    );
}

#[test]
fn a_message_that_is_not_one_of_the_window_is_refused() {
    let messages: [(&[u8], Fault); 12] = [
        (&[25, 4], Fault::NotAValue(4)),
        (&[], Fault::EndsEarly),
        (&[0], Fault::UnknownKind(0)),
        (&[255], Fault::UnknownKind(255)),
        (&[8, 0], Fault::GoesOn(1)),
        (&[17, 0], Fault::GoesOn(1)),
        (&[13, 2], Fault::NotAValue(2)),
        (&[2, 4], Fault::NotAValue(4)),
        (&[6, 6], Fault::NotAValue(6)),
        (&[10, 7, 0, 0, 0, 4], Fault::NotAValue(4)),
        (&[21, 4], Fault::NotAValue(4)),
        (&[4, 2, 0, 0, 0, 0x61], Fault::EndsEarly),
    ];
    for (bytes, fault) in messages {
        assert_eq!(Told::read(bytes), Err(fault));
    }
}

#[test]
fn a_length_that_is_no_finite_number_and_a_text_that_is_not_utf_8_are_refused() {
    let infinite = f32::INFINITY.to_le_bytes();
    let bytes = [&[1], &infinite[..]].concat();
    assert_eq!(Told::read(&bytes), Err(Fault::NotFinite));
    let refused = Told::read(&[4, 1, 0, 0, 0, 0xFF]);
    assert!(matches!(refused, Err(Fault::NotText(_))));
}

#[test]
fn messages_arrive_in_pieces_and_together() {
    let mut incoming = Incoming::default();
    incoming.add(&[5, 0, 0, 0, 9, 7]);
    assert_eq!(incoming.message(), Ok(None));
    incoming.add(&[0, 0, 0, 1, 0, 0, 0, 8, 1, 0]);
    assert_eq!(incoming.message(), Ok(Some(vec![9, 7, 0, 0, 0])));
    assert_eq!(incoming.message(), Ok(Some(vec![8])));
    assert_eq!(incoming.message(), Ok(None));
    incoming.add(&[0, 0, 8]);
    assert_eq!(incoming.message(), Ok(Some(vec![8])));
}

#[test]
fn a_length_outside_the_limits_is_refused() {
    for length in [0, 16_777_217] {
        let mut incoming = Incoming::default();
        incoming.add(&u32::to_le_bytes(length));
        assert_eq!(incoming.message(), Err(Fault::Length(length)));
    }
    let mut incoming = Incoming::default();
    incoming.add(&u32::to_le_bytes(16_777_216));
    assert_eq!(incoming.message(), Ok(None));
}
