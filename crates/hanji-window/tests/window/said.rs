#![cfg(test)]

use hanji_configuration::pipe::configuration::ConfigurationOfAWindow;
use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::shape::{Point, Size};
use hanji_configuration::pipe::told::{
    Allowed, Answer, Appearance, Button, Key, KeyPhase, KeysNotTaken, Letters, Metrics, Modifier,
    Modifiers, Mouse, MousePhase, Told, WindowState,
};
use hanji_window::said::Said;

const SIZE: Size = Size {
    width: 1200.0,
    height: 800.0,
};

fn told_by(said: &Said) -> Told {
    let mut incoming = Incoming::default();
    incoming.add(&said.message().unwrap());
    Told::read(&incoming.message().unwrap().unwrap()).unwrap()
}

#[test]
fn the_app_reads_the_state_of_the_window() {
    let still = WindowState {
        size: SIZE,
        scale: 1.0,
        is_active: true,
        is_visible: false,
        is_moving: false,
        appearance: Appearance::Light,
        milliseconds_of_a_double_click: 500,
    };
    let moving = WindowState {
        is_active: false,
        is_visible: true,
        ..still
    };
    let dark = WindowState {
        is_active: false,
        is_moving: true,
        appearance: Appearance::Dark,
        ..still
    };
    for state in [still, moving, dark] {
        assert_eq!(told_by(&Said::Window(state)), Told::Window(state));
    }
}

#[test]
fn the_app_reads_a_key_with_its_phase_and_letters() {
    for phase in [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Release] {
        let key = Key {
            phase,
            code: 258,
            modifiers: Modifiers::of(&[Modifier::Control]),
            text: "a".to_owned(),
            letters: Letters {
                given: "b".to_owned(),
                without_modifiers: "c".to_owned(),
                with_shift: "d".to_owned(),
                with_command: "e".to_owned(),
            },
        };
        assert_eq!(told_by(&Said::Key(key.clone())), Told::Key(key));
    }
}

#[test]
fn the_app_reads_what_is_allowed_a_click_and_whether_a_notification_was_given() {
    let answers = [
        Allowed::NotDecided,
        Allowed::Nothing,
        Allowed::Notifications,
        Allowed::NotificationsAndMarks,
    ];
    for allowed in answers {
        assert_eq!(
            told_by(&Said::WhatIsAllowed(allowed)),
            Told::WhatMacosAllows(allowed)
        );
    }
    assert_eq!(
        told_by(&Said::TheNotificationWasClicked(3)),
        Told::TheNotificationWasClicked(3)
    );
    for is_done in [true, false] {
        let answer = Answer { number: 3, is_done };
        assert_eq!(
            told_by(&Said::TheNotificationWasGiven(answer)),
            Told::TheNotificationWasGiven(answer)
        );
    }
}

#[test]
fn a_struck_key_a_letter_and_a_press_end_a_word_and_a_release_and_a_motion_do_not() {
    let key = |phase| {
        Said::Key(Key {
            phase,
            code: 0x31,
            modifiers: Modifiers::default(),
            text: " ".to_owned(),
            letters: Letters {
                given: " ".to_owned(),
                without_modifiers: " ".to_owned(),
                with_shift: " ".to_owned(),
                with_command: " ".to_owned(),
            },
        })
    };
    let mouse = |phase| {
        Said::Mouse(Mouse {
            phase,
            button: Button::Left,
            clicks: 1,
            modifiers: Modifiers::default(),
            point: Point { x: 1.0, y: 2.0 },
            milliseconds: 3,
        })
    };
    let ends = [
        key(KeyPhase::Press),
        key(KeyPhase::Repeat),
        Said::Text("a".to_owned()),
        mouse(MousePhase::Press),
        mouse(MousePhase::PressThatActivates),
    ];
    let does_not = [
        key(KeyPhase::Release),
        Said::Composition("하".to_owned()),
        mouse(MousePhase::Release),
        mouse(MousePhase::Drag),
        mouse(MousePhase::Motion),
        Said::ThePointerLeft,
    ];
    assert!(ends.iter().all(Said::ends_a_word));
    assert!(!does_not.iter().any(Said::ends_a_word));
}

#[test]
fn the_app_reads_what_was_chosen_and_the_fonts_of_one_width() {
    assert_eq!(told_by(&Said::ChosenInTheMenus(12)), Told::Chosen(12));
    for chosen_line in [Some(0), None] {
        assert_eq!(
            told_by(&Said::TheMenuEnded {
                number: 5,
                chosen_line,
            }),
            Told::TheMenuEnded {
                number: 5,
                chosen_line,
            }
        );
    }
    for folder in [Some("C:\\work\\폴더".to_owned()), None] {
        assert_eq!(
            told_by(&Said::TheFolderPanelEnded {
                number: 6,
                folder: folder.clone(),
            }),
            Told::TheFolderPanelEnded { number: 6, folder }
        );
    }
    let families = vec!["Consolas".to_owned(), "굴림체".to_owned()];
    assert_eq!(
        told_by(&Said::TheFontsOfOneWidth(families.clone())),
        Told::TheFontsOfOneWidth(families)
    );
}

#[test]
fn the_app_reads_the_configuration_of_the_other_window() {
    for configuration in [
        ConfigurationOfAWindow::ReadsTheFilesAgain,
        ConfigurationOfAWindow::IsTheDefault,
        ConfigurationOfAWindow::IsThatOfTheFiles,
    ] {
        assert_eq!(
            told_by(&Said::OfTheOtherWindow(configuration)),
            Told::OfTheOtherWindow(configuration)
        );
    }
}

#[test]
fn the_app_reads_the_keys_that_were_not_taken() {
    let keys = KeysNotTaken {
        of_other_programs: vec!["global:f5".to_owned()],
        without_use: vec!["global:f12".to_owned(), "global:cmd+opt+k".to_owned()],
    };
    assert_eq!(
        told_by(&Said::TheKeysNotTaken(keys.clone())),
        Told::TheKeysNotTaken(keys)
    );
}

#[test]
fn the_app_reads_a_text_a_composition_an_answer_and_the_metrics_of_the_font() {
    assert_eq!(
        told_by(&Said::Text("한".to_owned())),
        Told::Text("한".to_owned())
    );
    assert_eq!(
        told_by(&Said::Composition("하".to_owned())),
        Told::Composition("하".to_owned())
    );
    for is_done in [true, false] {
        let answer = Answer { number: 9, is_done };
        assert_eq!(told_by(&Said::Drawn(answer)), Told::Drawn(answer));
        assert_eq!(told_by(&Said::Opened(answer)), Told::Opened(answer));
    }
    let metrics = Metrics {
        number: 2,
        cell: Size {
            width: 8.0,
            height: 17.0,
        },
        width_in_pixels: 8,
        height_in_pixels: 17,
        line_of_macos: 1.25,
        line_of_the_terminal: 1.5,
        families_in_use: vec!["Cascadia Mono".to_owned()],
    };
    assert_eq!(
        told_by(&Said::Metrics(metrics.clone())),
        Told::Metrics(metrics)
    );
}
