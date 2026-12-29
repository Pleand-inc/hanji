#![cfg(test)]

use std::mem;

use hanji_configuration::keys::Combination;
use hanji_configuration::pipe::order::KeyFromEveryApp;
use hanji_configuration::pipe::told::KeysNotTaken;
use hanji_configuration::quick_terminal::QuickTerminalOptions;
use hanji_window::quick_terminal::asked::Asked;
use hanji_window::quick_terminal::keys::{Form, HoldsKeys, KeysToHold, Refusal};
use hanji_window::typing::{Held, LetterOfAKey};

const NOTHING: Held = Held {
    shift: false,
    control: false,
    alt: false,
};
const CONTROL_AND_ALT: Held = Held {
    shift: false,
    control: true,
    alt: true,
};
const VK_RETURN: u16 = 0x0D;
const VK_F5: u16 = 0x74;
const VK_OEM_1: u16 = 0xBA;
const VK_OEM_3: u16 = 0xC0;

const US: [(char, char); 4] = [('2', '2'), ('K', 'K'), ('T', 'T'), ('\u{BA}', ';')];
const KOREAN: [(char, char); 4] = [('2', '2'), ('K', 'ㅏ'), ('T', 'ㅅ'), ('\u{C0}', '`')];
const CYRILLIC: [(char, char); 3] = [('2', '2'), ('T', 'Е'), ('\u{BA}', 'Ж')];
const ANOTHER_PLACE_OF_THE_SIGN: [(char, char); 2] = [('T', 'T'), ('\u{C0}', ';')];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Call {
    Taken(Form),
    GivenBack(Form),
}

#[derive(Default)]
struct WindowsOfATest {
    calls: Vec<Call>,
    held: Vec<(i32, Form)>,
    refuses: Vec<(Form, Refusal)>,
}

impl HoldsKeys for WindowsOfATest {
    fn take(&mut self, number: i32, form: Form) -> Result<(), Refusal> {
        if let Some((_, refusal)) = self.refuses.iter().find(|(refused, _)| *refused == form) {
            return Err(*refusal);
        }
        assert!(self.held.iter().all(|(in_use, _)| *in_use != number));
        self.held.push((number, form));
        self.calls.push(Call::Taken(form));
        Ok(())
    }

    fn give_back(&mut self, number: i32) {
        let place = self.held.iter().position(|(in_use, _)| *in_use == number);
        let (_, form) = self.held.remove(place.unwrap());
        self.calls.push(Call::GivenBack(form));
    }
}

impl WindowsOfATest {
    fn calls(&mut self) -> Vec<Call> {
        mem::take(&mut self.calls)
    }
}

fn layout(keys: &[(char, char)]) -> Vec<LetterOfAKey> {
    keys.iter()
        .map(|(virtual_key, letter)| LetterOfAKey {
            virtual_key: u16::try_from(u32::from(*virtual_key)).unwrap(),
            letter: Some(*letter),
        })
        .collect()
}

fn key(written: &str) -> KeyFromEveryApp {
    let combination = Combination::written(written).unwrap();
    KeyFromEveryApp {
        written: format!("global:{written}"),
        modifiers: combination.held.modifiers(),
        key: combination.key.into(),
    }
}

fn keys(written: &[&str]) -> Vec<KeyFromEveryApp> {
    written.iter().map(|written| key(written)).collect()
}

fn form(virtual_key: u16, held: Held) -> Form {
    Form { held, virtual_key }
}

fn letter(letter: char) -> u16 {
    u16::try_from(u32::from(letter)).unwrap()
}

fn not_taken(of_other_programs: &[&str], without_use: &[&str]) -> KeysNotTaken {
    let owned = |keys: &[&str]| keys.iter().map(|key| (*key).to_owned()).collect();
    KeysNotTaken {
        of_other_programs: owned(of_other_programs),
        without_use: owned(without_use),
    }
}

#[test]
fn each_way_to_write_the_modifiers_has_the_keys_that_it_has_in_the_window() {
    let of_each = [
        ("cmd+k", [true, true, false]),
        ("cmd+shift+k", [true, true, true]),
        ("ctrl+k", [false, true, false]),
        ("ctrl+opt+k", [false, true, true]),
        ("opt+k", [false, false, true]),
        ("opt+shift+k", [true, false, true]),
    ];
    for (written, [shift, control, alt]) in of_each {
        let held = Held {
            shift,
            control,
            alt,
        };
        let expected = Some(form(letter('K'), held));
        assert_eq!(Form::of(&key(written), &layout(&US)), expected, "{written}");
    }
    for written in ["cmd+opt+k", "cmd+ctrl+k", "ctrl+shift+k"] {
        assert_eq!(Form::of(&key(written), &layout(&US)), None, "{written}");
    }
}

#[test]
fn a_key_with_a_name_is_found_without_the_layout_and_f12_is_none() {
    let of_each = [
        ("ctrl+opt+enter", VK_RETURN, CONTROL_AND_ALT),
        ("f5", VK_F5, NOTHING),
        ("ctrl+opt+up", 0x26, CONTROL_AND_ALT),
        ("ctrl+opt+delete", 0x2E, CONTROL_AND_ALT),
        ("f20", 0x83, NOTHING),
    ];
    for (written, virtual_key, held) in of_each {
        assert_eq!(
            Form::of(&key(written), &[]),
            Some(form(virtual_key, held)),
            "{written}"
        );
    }
    assert_eq!(Form::of(&key("f12"), &[]), None);
    assert_eq!(Form::of(&key("ctrl+opt+f12"), &[]), None);
}

#[test]
fn a_letter_a_digit_and_a_sign_are_found_in_the_layout() {
    let of_each = [
        (&US[..], "ctrl+opt+t", Some(letter('T'))),
        (&US[..], "ctrl+opt+;", Some(VK_OEM_1)),
        (&KOREAN[..], "ctrl+opt+t", Some(letter('T'))),
        (&KOREAN[..], "ctrl+opt+2", Some(letter('2'))),
        (&KOREAN[..], "ctrl+opt+`", Some(VK_OEM_3)),
        (&KOREAN[..], "ctrl+opt+;", None),
        (&CYRILLIC[..], "ctrl+opt+t", Some(letter('T'))),
        (&CYRILLIC[..], "ctrl+opt+;", None),
    ];
    for (keys, written, virtual_key) in of_each {
        let expected = virtual_key.map(|virtual_key| form(virtual_key, CONTROL_AND_ALT));
        assert_eq!(
            Form::of(&key(written), &layout(keys)),
            expected,
            "{written}"
        );
    }
}

#[test]
fn only_the_keys_that_differ_are_taken_and_given_back() {
    let mut windows = WindowsOfATest::default();
    let layout = layout(&US);
    let mut held = KeysToHold::default();
    let enter = form(VK_RETURN, CONTROL_AND_ALT);
    let f5 = form(VK_F5, NOTHING);
    let t = form(letter('T'), CONTROL_AND_ALT);
    let steps = [
        (&["ctrl+opt+enter"][..], vec![Call::Taken(enter)]),
        (&["f5", "ctrl+opt+enter"][..], vec![Call::Taken(f5)]),
        (
            &["ctrl+opt+t", "f5"][..],
            vec![Call::GivenBack(enter), Call::Taken(t)],
        ),
        (&["ctrl+opt+t", "f5"][..], vec![]),
        (&[][..], vec![Call::GivenBack(f5), Call::GivenBack(t)]),
    ];
    for (written, expected) in steps {
        let told = held.hold(keys(written), (&layout, &mut windows));
        assert_eq!(told, KeysNotTaken::default());
        assert_eq!(windows.calls(), expected, "{written:?}");
    }
}

#[test]
fn each_refused_key_is_told_by_its_reason_and_the_others_are_held() {
    let mut windows = WindowsOfATest::default();
    let refused = [
        (form(VK_F5, NOTHING), Refusal::AnotherProgramHasIt),
        (form(letter('K'), CONTROL_AND_ALT), Refusal::Other),
    ];
    windows.refuses = refused.to_vec();
    let mut held = KeysToHold::default();
    let asked = keys(&["f5", "ctrl+opt+enter", "ctrl+opt+k", "f12", "cmd+opt+k"]);

    let told = held.hold(asked, (&layout(&US), &mut windows));

    let without_use = ["global:ctrl+opt+k", "global:f12", "global:cmd+opt+k"];
    assert_eq!(told, not_taken(&["global:f5"], &without_use));
    let enter = form(VK_RETURN, CONTROL_AND_ALT);
    assert_eq!(windows.calls(), [Call::Taken(enter)]);
}

#[test]
fn a_refused_key_is_taken_when_it_is_asked_for_again_after_the_other_program_ended() {
    let mut windows = WindowsOfATest::default();
    let f5 = form(VK_F5, NOTHING);
    windows.refuses = vec![(f5, Refusal::AnotherProgramHasIt)];
    let mut held = KeysToHold::default();
    let told = held.hold(keys(&["f5"]), (&[], &mut windows));
    assert_eq!(told, not_taken(&["global:f5"], &[]));

    windows.refuses.clear();
    assert_eq!(held.ask(&mut windows), KeysNotTaken::default());
    assert_eq!(windows.calls(), [Call::Taken(f5)]);

    assert_eq!(held.ask(&mut windows), KeysNotTaken::default());
    assert_eq!(windows.calls(), []);
}

#[test]
fn a_sign_is_followed_to_its_place_in_another_layout() {
    let mut windows = WindowsOfATest::default();
    let mut held = KeysToHold::default();
    held.hold(
        keys(&["ctrl+opt+;", "ctrl+opt+t"]),
        (&layout(&US), &mut windows),
    );
    windows.calls();
    let before = form(VK_OEM_1, CONTROL_AND_ALT);
    let after = form(VK_OEM_3, CONTROL_AND_ALT);

    assert_eq!(held.follow((&layout(&US), &mut windows)), None);
    let told = held.follow((&layout(&ANOTHER_PLACE_OF_THE_SIGN), &mut windows));
    assert_eq!(told, Some(KeysNotTaken::default()));
    assert_eq!(
        windows.calls(),
        [Call::GivenBack(before), Call::Taken(after)]
    );

    let told = held.follow((&layout(&KOREAN), &mut windows));
    assert_eq!(told, Some(not_taken(&[], &["global:ctrl+opt+;"])));
    assert_eq!(windows.calls(), [Call::GivenBack(after)]);
}

#[test]
fn only_keys_with_a_letter_a_digit_or_a_sign_hang_on_the_layout() {
    let mut windows = WindowsOfATest::default();
    let mut held = KeysToHold::default();
    assert!(!held.hang_on_the_layout());
    held.hold(keys(&["f5"]), (&[], &mut windows));
    assert!(!held.hang_on_the_layout());
    held.hold(keys(&["f5", "ctrl+opt+2"]), (&[], &mut windows));
    assert!(held.hang_on_the_layout());
}

#[test]
fn the_quick_terminal_is_made_for_a_key_or_a_command_alone() {
    let asked = [
        (Asked::HoldTheKeys(keys(&["f5"])), true),
        (Asked::ShowOrHide, true),
        (Asked::UseTheOptions(QuickTerminalOptions::default()), false),
        (Asked::HoldTheKeys(Vec::new()), false),
        (Asked::AskWindowsAgain, false),
    ];
    for (asked, expected) in asked {
        assert_eq!(asked.needs_the_quick_terminal(), expected, "{asked:?}");
    }
}
