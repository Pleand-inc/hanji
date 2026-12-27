#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/keyboard.rs"]
mod keyboard;
#[path = "program_on_windows/stage.rs"]
mod stage;

use std::process::Command;

use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, Modifiers, Told};
use winsafe::co;

use keyboard::{
    A, C, CONTROL, ENTER, SHIFT, down, send, strike, strike_the_left_arrow, strike_with,
};
use stage::{Stage, wait_until};

const ALT: u16 = 0x38;
const TAB: u16 = 0x0F;
const B: u16 = 0x30;
const HAN: u16 = 0xD55C;

#[derive(PartialEq, Debug)]
struct Arrived {
    phase: KeyPhase,
    code: u16,
    modifiers: Modifiers,
    text: String,
}

fn arrived((phase, code): (KeyPhase, u16), modifiers: &[Modifier], text: &str) -> Arrived {
    Arrived {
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

fn keys(stage: &Stage) -> Vec<Arrived> {
    let of_the_key = |key: Key| Arrived {
        phase: key.phase,
        code: key.code,
        modifiers: key.modifiers,
        text: key.text,
    };
    stage
        .told()
        .into_iter()
        .filter_map(|told| {
            let Told::Key(key) = told else {
                return None;
            };
            Some(of_the_key(key))
        })
        .collect()
}

fn come_to_the_front(stage: &Stage) {
    let activation = format!(
        "(New-Object -ComObject WScript.Shell).AppActivate({})",
        stage.hanji.id()
    );
    let is_in_front = || {
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &activation])
            .output()
            .unwrap();
        stage.last_state(|_| true).is_active
    };
    assert!(wait_until(is_in_front));
}

#[test]
fn keys_that_are_struck_in_the_window_arrive_at_the_app() {
    let stage = Stage::open("types");
    come_to_the_front(&stage);

    strike(A);
    strike_with(CONTROL, C);
    strike_with(ALT, B);
    strike_with(SHIFT, TAB);
    strike_the_left_arrow();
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
    wait_until(|| keys(&stage).len() >= expected.len());
    assert_eq!(keys(&stage), expected);
    let after_the_syllable: Vec<Told> = stage
        .told()
        .into_iter()
        .skip_while(|told| *told != Told::Text("한".to_owned()))
        .collect();
    assert!(
        matches!(after_the_syllable.as_slice(), [_, Told::Key(enter), ..] if enter.code == 0x24)
    );
}
