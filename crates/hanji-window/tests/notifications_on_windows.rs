#![cfg(windows)]
#![cfg(test)]

#[path = "program_on_windows/message_of_a_made_button.rs"]
mod message_of_a_made_button;
#[path = "program_on_windows/orders.rs"]
mod orders;
#[path = "program_on_windows/stage.rs"]
mod stage;
#[path = "program_on_windows/windows_of_a_process.rs"]
mod windows_of_a_process;

use std::env;
use std::fs::{self, File};
use std::path::PathBuf;

use hanji_configuration::pipe::order::{Act, Notification, Order};
use hanji_configuration::pipe::told::{Allowed, Answer, Told};
use hanji_window::picture_of_the_notifications::{FILE_OF_THE_PICTURE, PICTURE};
use hanji_window::windows::notifier::{
    IDENTITY_OF_HANJI, NAME_OF_HANJI, VALUE_OF_THE_ICON, VALUE_OF_THE_NAME, key_of,
};
use windows::UI::Notifications::ToastNotificationManager;
use windows::core::HSTRING;
use winsafe::{HKEY, HWND, RegistryValue, co};

use message_of_a_made_button::send_the_message_of_a_made_button_to;
use orders::send;
use stage::{Stage, wait_until};
use windows_of_a_process::visible_windows_of;

const FILE_OF_THE_ONE_WINDOW_PROGRAM: &str = "hanji-notifications-of-the-tests";

fn alone_with_the_notifications_of_hanji() -> File {
    let one = File::create(env::temp_dir().join(FILE_OF_THE_ONE_WINDOW_PROGRAM)).unwrap();
    one.lock().unwrap();
    one
}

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

fn value_of_hanji(name: &str) -> String {
    let key = key_of(IDENTITY_OF_HANJI);
    let value = HKEY::CURRENT_USER.RegGetValue(Some(&key), Some(name), co::RRF::RT_REG_SZ);
    let Ok(RegistryValue::Sz(value)) = value else {
        panic!("the registry holds no {name} of hanji");
    };
    value
}

#[test]
fn the_window_program_tells_what_is_allowed_and_has_written_the_name_and_the_icon_of_hanji() {
    let alone = alone_with_the_notifications_of_hanji();
    let stage = opened("allowed");
    send(&stage, &Order::AskWhatMacosAllows);
    assert_eq!(allowed_as_told(&stage, 1), Allowed::NotificationsAndMarks);
    assert_eq!(value_of_hanji(VALUE_OF_THE_NAME), NAME_OF_HANJI);
    let folder = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap()).join(NAME_OF_HANJI);
    let picture = PathBuf::from(value_of_hanji(VALUE_OF_THE_ICON));
    assert_eq!(picture, folder.join(FILE_OF_THE_PICTURE));
    assert!(fs::read(picture).unwrap() == PICTURE);
    drop(alone);
}

#[test]
fn the_window_program_goes_on_after_a_mark_and_after_its_button_was_made() {
    let alone = alone_with_the_notifications_of_hanji();
    let stage = opened("mark");
    send(&stage, &Order::MarkTheIcon(2));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 1);
    send_the_message_of_a_made_button_to(stage.hanji.id());
    send(&stage, &Order::MarkTheIcon(0));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 2);
    drop(alone);
}

#[test]
fn the_notification_of_a_run_is_gone_after_the_order_to_end() {
    let alone = alone_with_the_notifications_of_hanji();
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
    drop(alone);
}

#[test]
fn a_window_program_that_starts_takes_away_what_a_killed_one_left() {
    let alone = alone_with_the_notifications_of_hanji();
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
    drop(alone);
}

#[test]
fn a_window_as_large_as_the_screen_keeps_its_size_on_the_order_to_show_it() {
    let alone = alone_with_the_notifications_of_hanji();
    let stage = opened("largest");
    let window = window_of(&stage);
    window.ShowWindow(co::SW::SHOWMAXIMIZED);
    assert!(window.IsZoomed());
    send(&stage, &Order::Act(Act::ShowTheWindow));
    send(&stage, &Order::AskWhatMacosAllows);
    allowed_as_told(&stage, 1);
    assert!(window.IsZoomed());
    drop(alone);
}
