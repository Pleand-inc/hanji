#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/front.rs"]
mod front;
#[path = "program_on_windows/keyboard.rs"]
mod keyboard;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/strokes.rs"]
mod strokes;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::{KeyPhase, Modifier, Modifiers, Told};
use winsafe::{AllowSetForegroundWindow, LockSetForegroundWindow, co};

use front::{alone_at_the_keyboard, come_to_the_front, process_and_title_of_what_is_in_front};
use keyboard::{A, ALT, C, CONTROL, ENTER, HeldDown, LEFT_ARROW, SHIFT, down, strike_with, up};
use stage::{Stage, wait_until};
use strokes::{send, strike, strike_the_extended};

const TAB: u16 = 0x0F;
const B: u16 = 0x30;
const R: u16 = 0x13;
const T: u16 = 0x14;
const HAN: u16 = 0xD55C;

const CODE_OF_CONTROL: u16 = 0x3B;
const CODE_OF_SHIFT: u16 = 0x38;
const CODE_OF_ALT: u16 = 0x3A;

const CMD: &[Modifier] = &[Modifier::Command];
const CMD_AND_SHIFT: &[Modifier] = &[Modifier::Command, Modifier::Shift];
const OPTION: &[Modifier] = &[Modifier::Option];
const OPTION_AND_SHIFT: &[Modifier] = &[Modifier::Option, Modifier::Shift];

#[derive(PartialEq, Debug)]
enum Arrived {
    Key {
        phase: KeyPhase,
        code: u16,
        modifiers: Modifiers,
        text: String,
    },
    Modifier {
        code: u16,
        after_it: Modifiers,
    },
}

fn arrived((phase, code): (KeyPhase, u16), modifiers: &[Modifier], text: &str) -> Arrived {
    Arrived::Key {
        phase,
        code,
        modifiers: Modifiers::of(modifiers),
        text: text.to_owned(),
    }
}

fn press((code, modifiers): (u16, &[Modifier]), text: &str) -> Arrived {
    arrived((KeyPhase::Press, code), modifiers, text)
}

fn release((code, modifiers): (u16, &[Modifier])) -> Arrived {
    arrived((KeyPhase::Release, code), modifiers, "")
}

fn modifier(code: u16, after_it: &[Modifier]) -> Arrived {
    Arrived::Modifier {
        code,
        after_it: Modifiers::of(after_it),
    }
}

fn keys_and_modifiers(stage: &Stage) -> Vec<Arrived> {
    let mut all = Vec::new();
    for told in stage.told() {
        if let Told::Key(key) = told {
            all.push(Arrived::Key {
                phase: key.phase,
                code: key.code,
                modifiers: key.modifiers,
                text: key.text,
            });
        } else if let Told::ModifierKey(key) = told {
            all.push(Arrived::Modifier {
                code: key.code,
                after_it: key.modifiers_after_it,
            });
        }
    }
    all
}

fn keys(stage: &Stage) -> Vec<Arrived> {
    let mut all = keys_and_modifiers(stage);
    all.retain(|arrived| matches!(arrived, Arrived::Key { .. }));
    all
}

fn assert_that_the_keys_arrive(stage: &Stage, (strike_them, expected): (fn(), &[Arrived])) {
    let before = keys_and_modifiers(stage).len();
    strike_them();
    let mut come = Vec::new();
    wait_until(|| {
        come = keys_and_modifiers(stage).split_off(before);
        come.len() >= expected.len()
    });
    let in_front = process_and_title_of_what_is_in_front();
    assert_eq!(come, expected, "in front is {in_front:?}");
}

#[test]
fn keys_that_are_struck_in_the_window_arrive_at_the_app() {
    alone_at_the_keyboard("types", |stage| {
        strike(A);
        strike_with(CONTROL, C);
        strike_with(ALT, B);
        strike_with(SHIFT, TAB);
        strike_the_extended(LEFT_ARROW);
        down(A);
        down(A);
        strike(A);
        send(HAN, co::KEYEVENTF::UNICODE);
        send(HAN, co::KEYEVENTF::UNICODE | co::KEYEVENTF::KEYUP);
        strike(ENTER);

        let expected = [
            press((0x00, &[]), "a"),
            release((0x00, &[])),
            press((0x08, &[Modifier::Control]), ""),
            release((0x08, &[Modifier::Control])),
            press((0x0B, &[Modifier::Option]), ""),
            release((0x0B, &[Modifier::Option])),
            press((0x30, &[Modifier::Shift]), ""),
            release((0x30, &[Modifier::Shift])),
            press((0x7B, &[]), ""),
            release((0x7B, &[])),
            press((0x00, &[]), "a"),
            arrived((KeyPhase::Repeat, 0x00), &[], "a"),
            arrived((KeyPhase::Repeat, 0x00), &[], "a"),
            release((0x00, &[])),
            press((0x24, &[]), ""),
            release((0x24, &[])),
        ];
        wait_until(|| keys(stage).len() >= expected.len());
        assert_eq!(keys(stage), expected);
        let after_the_syllable: Vec<Told> = stage
            .told()
            .into_iter()
            .skip_while(|told| *told != Told::Text("한".to_owned()))
            .collect();
        assert!(matches!(
            after_the_syllable.as_slice(),
            [_, Told::Key(enter), ..] if enter.code == 0x24
        ));
    });
}

#[test]
fn control_and_shift_arrive_as_cmd_and_alt_beside_them_as_shift() {
    alone_at_the_keyboard("cmd", |stage| {
        let strike_them = || {
            down(CONTROL);
            down(SHIFT);
            strike(T);
            down(ALT);
            strike(R);
            up(ALT);
            up(SHIFT);
            up(CONTROL);
        };
        let expected = [
            modifier(CODE_OF_CONTROL, &[Modifier::Control]),
            modifier(CODE_OF_SHIFT, CMD),
            press((0x11, CMD), ""),
            release((0x11, CMD)),
            modifier(CODE_OF_ALT, CMD_AND_SHIFT),
            press((0x0F, CMD_AND_SHIFT), ""),
            release((0x0F, CMD_AND_SHIFT)),
            modifier(CODE_OF_ALT, CMD),
            modifier(CODE_OF_SHIFT, &[Modifier::Control]),
            modifier(CODE_OF_CONTROL, &[]),
        ];
        assert_that_the_keys_arrive(stage, (strike_them, &expected));
    });
}

#[test]
fn alt_without_control_arrives_as_option() {
    alone_at_the_keyboard("option", |stage| {
        let strike_them = || {
            strike_with(ALT, B);
            down(ALT);
            strike_with(SHIFT, B);
            up(ALT);
        };
        let expected = [
            modifier(CODE_OF_ALT, OPTION),
            press((0x0B, OPTION), ""),
            release((0x0B, OPTION)),
            modifier(CODE_OF_ALT, &[]),
            modifier(CODE_OF_ALT, OPTION),
            modifier(CODE_OF_SHIFT, OPTION_AND_SHIFT),
            press((0x0B, OPTION_AND_SHIFT), ""),
            release((0x0B, OPTION_AND_SHIFT)),
            modifier(CODE_OF_SHIFT, OPTION),
            modifier(CODE_OF_ALT, &[]),
        ];
        assert_that_the_keys_arrive(stage, (strike_them, &expected));
    });
}

#[test]
fn control_and_shift_that_are_released_in_another_window_are_told_as_released() {
    alone_at_the_keyboard("left", |stage| {
        let before = keys_and_modifiers(stage).len();
        let control = HeldDown::from_now_on(CONTROL);
        let shift = HeldDown::from_now_on(SHIFT);
        assert!(wait_until(|| keys_and_modifiers(stage).len() >= before + 2));
        let other = Stage::open("in-front");
        come_to_the_front(&other);
        assert!(wait_until(|| keys_and_modifiers(stage).len() >= before + 3));
        drop((shift, control));

        let expected = [
            modifier(CODE_OF_CONTROL, &[Modifier::Control]),
            modifier(CODE_OF_SHIFT, CMD),
            modifier(CODE_OF_SHIFT, &[]),
        ];
        assert_eq!(keys_and_modifiers(stage).split_off(before), expected);
    });
}

fn is_active(stage: &Stage) -> bool {
    stage.last_state(|_| true).is_active
}

fn in_front_of(stage: &Stage) -> Stage {
    let other = Stage::open("in-front");
    come_to_the_front(&other);
    assert!(wait_until(|| !is_active(stage)));
    other
}

fn wait_until_the_orders_so_far_were_followed(stage: &Stage) {
    for answers_awaited in 1..=2 {
        orders::send(stage, &Order::AskWhatMacosAllows);
        let is_answer = |told: &Told| matches!(told, Told::WhatMacosAllows(_));
        let answers = || stage.told().iter().filter(|told| is_answer(told)).count();
        assert!(wait_until(|| answers() == answers_awaited));
    }
}

#[test]
fn a_window_that_comes_to_the_front_on_the_order_has_the_keyboard() {
    alone_at_the_keyboard("comes-to-the-front", |stage| {
        let other = in_front_of(stage);
        AllowSetForegroundWindow(Some(stage.hanji.id())).unwrap();

        orders::send(stage, &Order::Act(Act::ShowTheWindow));

        let is_told = wait_until(|| is_active(stage));
        let in_front = process_and_title_of_what_is_in_front();
        assert!(is_told, "in front is {in_front:?}");
        let expected = [press((0x00, &[]), "a"), release((0x00, &[]))];
        assert_that_the_keys_arrive(stage, (|| strike(A), &expected));
        drop(other);
    });
}

#[test]
fn a_window_that_windows_keeps_behind_another_one_is_not_told_as_active() {
    alone_at_the_keyboard("stays-behind", |stage| {
        let other = in_front_of(stage);
        LockSetForegroundWindow(co::LSFW::LOCK).unwrap();

        orders::send(stage, &Order::Act(Act::ShowTheWindow));
        wait_until_the_orders_so_far_were_followed(stage);

        LockSetForegroundWindow(co::LSFW::UNLOCK).unwrap();
        let in_front = process_and_title_of_what_is_in_front().map(|(process, _)| process);
        assert_eq!(in_front, Some(other.hanji.id()));
        assert!(!is_active(stage));
    });
}

#[test]
fn a_window_that_is_minimised_on_the_order_is_told_as_not_active() {
    alone_at_the_keyboard("leaves-the-keyboard", |stage| {
        orders::send(stage, &Order::Act(Act::MinimiseTheWindow));

        assert!(wait_until(|| !is_active(stage)));
        wait_until_the_orders_so_far_were_followed(stage);
        assert!(!is_active(stage));
    });
}

#[test]
#[ignore = "the input language of the computer has to be Polish"]
fn a_letter_of_alt_gr_with_shift_arrives_as_a_text_and_not_as_a_key_of_cmd() {
    alone_at_the_keyboard("alt-gr", |stage| {
        let alt_gr = co::KEYEVENTF::SCANCODE | co::KEYEVENTF::EXTENDEDKEY;
        down(SHIFT);
        send(ALT, alt_gr);
        strike(A);
        send(ALT, alt_gr | co::KEYEVENTF::KEYUP);
        up(SHIFT);

        let expected = [
            press((0x00, &[Modifier::Shift]), "Ą"),
            release((0x00, &[Modifier::Shift])),
        ];
        wait_until(|| keys(stage).len() >= expected.len());
        assert_eq!(keys(stage), expected);
    });
}
