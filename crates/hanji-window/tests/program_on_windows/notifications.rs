#![cfg(test)]

use hanji_configuration::pipe::order::{Act, Notification, Order};
use hanji_configuration::pipe::told::{Allowed, Answer, Told};
use hanji_window::windows::notifier::{
    IDENTITY_OF_HANJI, NAME_OF_HANJI, VALUE_OF_THE_NAME, key_of,
};
use windows::UI::Notifications::ToastNotificationManager;
use windows::core::HSTRING;
use winsafe::{HKEY, HWND, RegistryValue, co};

use super::message_of_a_made_button::send_the_message_of_a_made_button_to;
use super::orders::send;
use super::stage::{Stage, wait_until};
use super::windows_of_a_process::visible_windows_of;

fn opened(name: &str) -> Stage {
    let stage = Stage::open(name);
    stage.last_state(|state| state.is_visible);
    stage
}

fn window_of(stage: &Stage) -> HWND {
    visible_windows_of(stage.hanji.id()).pop().unwrap()
}

fn allowed_as_told(stage: &Stage, times: usize) -> Allowed {
    stage.last_told(|_| {
        let mut answers = stage.told().into_iter().filter_map(|told| {
            if let Told::WhatMacosAllows(allowed) = told {
                Some(allowed)
            } else {
                None
            }
        });
        answers.nth(times - 1)
    })
}

fn answer_for_the_notification(stage: &Stage) -> Answer {
    stage.last_told(|told| {
        if let Told::TheNotificationWasGiven(answer) = told {
            Some(answer)
        } else {
            None
        }
    })
}

fn give_a_notification(stage: &Stage) {
    send(
        stage,
        &Order::GiveTheNotification(Notification {
            number: 3,
            title: "결제".to_owned(),
            subtitle: String::new(),
            text: "완료".to_owned(),
        }),
    );
}

fn runs_with_a_notification_of_hanji() -> Vec<String> {
    let history = ToastNotificationManager::History().unwrap();
    let held = history
        .GetHistoryWithId(&HSTRING::from(IDENTITY_OF_HANJI))
        .unwrap();
    held.into_iter()
        .map(|toast| toast.Group().unwrap().to_string_lossy())
        .collect()
}

fn windows_comes_to_hold_a_notification_of(run: &str) -> bool {
    wait_until(|| {
        runs_with_a_notification_of_hanji()
            .iter()
            .any(|held| held == run)
    })
}

fn windows_comes_to_hold_no_notification_of(run: &str) -> bool {
    wait_until(|| {
        runs_with_a_notification_of_hanji()
            .iter()
            .all(|held| held != run)
    })
}

#[test]
fn the_window_program_tells_what_is_allowed_and_has_written_the_name_of_hanji() {
    let stage = opened("allowed");
    send(&stage, &Order::AskWhatMacosAllows);
    assert_eq!(allowed_as_told(&stage, 1), Allowed::NotificationsAndMarks);
    let name = HKEY::CURRENT_USER.RegGetValue(
        Some(&key_of(IDENTITY_OF_HANJI)),
        Some(VALUE_OF_THE_NAME),
        co::RRF::RT_REG_SZ,
    );
    let Ok(RegistryValue::Sz(name)) = name else {
        panic!("the registry holds no name of hanji");
    };
    assert_eq!(name, NAME_OF_HANJI);
}

#[test]
fn the_window_program_goes_on_after_a_mark_and_after_its_button_was_made() {
    let stage = opened("mark");
    send(&stage, &Order::MarkTheIcon(2));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 1);
    send_the_message_of_a_made_button_to(stage.hanji.id());
    send(&stage, &Order::MarkTheIcon(0));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 2);
}

#[test]
fn the_notification_of_a_run_is_gone_after_the_order_to_end() {
    let mut stage = opened("ends");
    let run = stage.hanji.id().to_string();
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 1);
    give_a_notification(&stage);
    assert_eq!(
        answer_for_the_notification(&stage),
        Answer {
            number: 3,
            is_done: true
        }
    );
    assert!(windows_comes_to_hold_a_notification_of(&run));
    send(&stage, &Order::End);
    assert!(stage.hanji.wait().unwrap().success());
    assert!(windows_comes_to_hold_no_notification_of(&run));
}

#[test]
fn a_window_program_that_starts_takes_away_what_a_killed_one_left() {
    let mut killed = opened("killed");
    let run = killed.hanji.id().to_string();
    give_a_notification(&killed);
    assert!(answer_for_the_notification(&killed).is_done);
    assert!(windows_comes_to_hold_a_notification_of(&run));
    killed.hanji.kill().unwrap();
    killed.hanji.wait().unwrap();
    let after = opened("after-the-killed");
    send(&after, &Order::AskWhatMacosAllows);
    allowed_as_told(&after, 1);
    assert!(windows_comes_to_hold_no_notification_of(&run));
}

#[test]
fn a_window_as_large_as_the_screen_keeps_its_size_on_the_order_to_show_it() {
    let stage = opened("largest");
    let window = window_of(&stage);
    window.ShowWindow(co::SW::SHOWMAXIMIZED);
    assert!(window.IsZoomed());
    send(&stage, &Order::Act(Act::ShowTheWindow));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 1);
    assert!(window.IsZoomed());
}
