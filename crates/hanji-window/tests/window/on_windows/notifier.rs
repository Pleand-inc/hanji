#![cfg(test)]

use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::order::Notification;
use hanji_configuration::pipe::told::{Allowed, Answer, Told};
use hanji_window::picture_of_the_notifications::{FILE_OF_THE_PICTURE, PICTURE};
use hanji_window::windows::notifier::{
    Errand, NAME_OF_HANJI, Notifier, VALUE_OF_THE_ICON, VALUE_OF_THE_NAME, Whose, allowed_by,
    key_of,
};
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager,
};
use windows::core::HSTRING;
use winsafe::{HKEY, RegistryValue, co};

const LONGEST_WAIT: Duration = Duration::from_secs(30);
const PAUSE_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);
const SETTINGS_OF_WINDOWS: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings";
const HALF_OF_A_PAIR: u16 = 0xD800;

struct Trial {
    identity: String,
    folder: PathBuf,
    notifier: Option<Notifier>,
    errands: Sender<Errand>,
    told: Receiver<Vec<u8>>,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Held {
    number: String,
    run: String,
    lines: Vec<String>,
    is_silent: bool,
}

fn identity_of(name: &str) -> String {
    format!("hanji.test-{}-{name}", process::id())
}

fn folder_of(identity: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{identity}.pictures"))
}

fn trial_of(identity: &str, run: &str) -> Trial {
    trial_in(&folder_of(identity), identity, run)
}

fn trial_in(folder: &Path, identity: &str, run: &str) -> Trial {
    let (to_the_app, told) = mpsc::channel();
    let whose = Whose {
        identity: identity.to_owned(),
        run: run.to_owned(),
        folder_of_the_picture: Some(folder.to_owned()),
    };
    let notifier = Notifier::start(whose, to_the_app);
    Trial {
        identity: identity.to_owned(),
        folder: folder.to_owned(),
        errands: notifier.line(),
        notifier: Some(notifier),
        told,
    }
}

fn trial(name: &str) -> Trial {
    trial_of(&identity_of(name), "the-run")
}

fn held_of(toast: &ToastNotification) -> Held {
    let content = toast.Content().unwrap();
    let texts = content
        .GetElementsByTagName(&HSTRING::from("text"))
        .unwrap();
    let lines = (0..texts.Length().unwrap())
        .map(|place| {
            texts
                .Item(place)
                .unwrap()
                .InnerText()
                .unwrap()
                .to_string_lossy()
        })
        .collect();
    Held {
        number: toast.Tag().unwrap().to_string_lossy(),
        run: toast.Group().unwrap().to_string_lossy(),
        lines,
        is_silent: content
            .GetXml()
            .unwrap()
            .to_string_lossy()
            .contains(r#"silent="true""#),
    }
}

fn held_under(identity: &str) -> Vec<Held> {
    let history = ToastNotificationManager::History().unwrap();
    let all = history.GetHistoryWithId(&HSTRING::from(identity)).unwrap();
    let mut held: Vec<Held> = all.into_iter().map(|toast| held_of(&toast)).collect();
    held.sort();
    held
}

fn held_at_last(identity: &str, is_so: impl Fn(&[Held]) -> bool) -> Vec<Held> {
    let begun = Instant::now();
    loop {
        let held = held_under(identity);
        if is_so(&held) || begun.elapsed() > LONGEST_WAIT {
            return held;
        }
        thread::sleep(PAUSE_BETWEEN_TWO_LOOKS);
    }
}

fn notification(number: u32, [title, subtitle, text]: [&str; 3]) -> Notification {
    Notification {
        number,
        title: title.to_owned(),
        subtitle: subtitle.to_owned(),
        text: text.to_owned(),
    }
}

impl Trial {
    fn told(&self) -> Told {
        let mut incoming = Incoming::default();
        incoming.add(&self.told.recv_timeout(LONGEST_WAIT).unwrap());
        Told::read(&incoming.message().unwrap().unwrap()).unwrap()
    }

    fn allowed(&self) -> Allowed {
        self.errands.send(Errand::TellWhatIsAllowed).unwrap();
        let Told::WhatMacosAllows(allowed) = self.told() else {
            panic!("the notifier told another thing than what is allowed");
        };
        allowed
    }

    fn give(&self, number: u32, lines: [&str; 3]) -> Answer {
        let given = Errand::Give(notification(number, lines));
        self.errands.send(given).unwrap();
        let Told::TheNotificationWasGiven(answer) = self.told() else {
            panic!("the notifier told another thing than that a notification was given");
        };
        answer
    }

    fn take_away(&self, number: u32) {
        self.errands.send(Errand::TakeAway(number)).unwrap();
        self.allowed();
    }

    fn name(&self) -> Option<String> {
        self.value(VALUE_OF_THE_NAME)
    }

    fn value(&self, name: &str) -> Option<String> {
        let key = key_of(&self.identity);
        let value = HKEY::CURRENT_USER.RegGetValue(Some(&key), Some(name), co::RRF::RT_REG_SZ);
        match value {
            Ok(RegistryValue::Sz(value)) => Some(value),
            _ => None,
        }
    }

    fn picture(&self) -> PathBuf {
        self.folder.join(FILE_OF_THE_PICTURE)
    }

    fn path_of_the_picture(&self) -> String {
        self.picture().to_str().unwrap().to_owned()
    }

    fn numbers_at_last(&self, awaited: &[&str]) -> Vec<String> {
        let numbers_of = |held: &[Held]| -> Vec<String> {
            held.iter().map(|held| held.number.clone()).collect()
        };
        numbers_of(&held_at_last(&self.identity, |held| {
            numbers_of(held) == awaited
        }))
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        drop(self.notifier.take());
        fs::remove_dir_all(&self.folder).unwrap_or_default();
        if self.identity.is_empty() {
            return;
        }
        let history = ToastNotificationManager::History().unwrap();
        history
            .ClearWithId(&HSTRING::from(self.identity.as_str()))
            .unwrap_or_default();
        for key in [
            key_of(&self.identity),
            format!("{SETTINGS_OF_WINDOWS}\\{}", self.identity),
        ] {
            HKEY::CURRENT_USER
                .RegDeleteTree(Some(&key))
                .unwrap_or_default();
        }
    }
}

#[test]
fn windows_holds_a_notification_with_its_lines_and_without_a_sound_and_the_app_is_told() {
    let trial = trial("lines");
    assert_eq!(trial.allowed(), Allowed::NotificationsAndMarks);
    let answer = trial.give(3, ["결제", "payment", "허락 필요"]);
    assert_eq!(
        answer,
        Answer {
            number: 3,
            is_done: true
        }
    );
    let held = Held {
        number: "3".to_owned(),
        run: "the-run".to_owned(),
        lines: ["결제", "payment", "허락 필요"].map(str::to_owned).to_vec(),
        is_silent: true,
    };
    assert_eq!(
        held_at_last(&trial.identity, |all| all == [held.clone()]),
        [held]
    );
}

#[test]
fn windows_reads_the_lines_that_hold_markup_as_they_were_ordered() {
    let trial = trial("markup");
    trial.give(3, ["a <b>", "c & d", "\"e\" 'f'"]);
    trial.give(4, ["결제", "", "완료"]);
    let lines: Vec<Vec<String>> = held_at_last(&trial.identity, |held| held.len() == 2)
        .into_iter()
        .map(|held| held.lines)
        .collect();
    assert_eq!(
        lines,
        [vec!["a <b>", "c & d", "\"e\" 'f'"], vec!["결제", "완료"]]
    );
}

#[test]
fn a_notification_with_a_number_that_windows_holds_takes_its_place() {
    let trial = trial("same-number");
    trial.give(3, ["결제", "", "완료"]);
    trial.give(3, ["결제", "", "오류"]);
    let held = held_at_last(
        &trial.identity,
        |held| matches!(held, [only] if only.lines == ["결제", "오류"]),
    );
    let [only] = held.as_slice() else {
        panic!("Windows holds {held:?}");
    };
    assert_eq!(only.lines, ["결제", "오류"]);
}

#[test]
fn one_notification_is_taken_away_by_its_number_and_the_others_stay() {
    let trial = trial("two-numbers");
    trial.give(3, ["결제", "", "완료"]);
    trial.give(4, ["배포", "", "완료"]);
    assert_eq!(trial.numbers_at_last(&["3", "4"]), ["3", "4"]);
    trial.take_away(3);
    assert_eq!(trial.numbers_at_last(&["4"]), ["4"]);
    trial.take_away(9);
    assert_eq!(trial.numbers_at_last(&["4"]), ["4"]);
}

#[test]
fn the_name_of_hanji_is_written_when_the_notifier_is_asked_and_not_before() {
    let trial = trial("name");
    trial.give(3, ["결제", "", "완료"]);
    assert_eq!(trial.name(), None);
    trial.allowed();
    assert_eq!(trial.name(), Some(NAME_OF_HANJI.to_owned()));
}

fn write_the_name_as_a_version_without_an_icon_did(identity: &str) {
    let (key, _) = HKEY::CURRENT_USER
        .RegCreateKeyEx(
            &key_of(identity),
            None,
            co::REG_OPTION::NON_VOLATILE,
            co::KEY::SET_VALUE,
            None,
        )
        .unwrap();
    let name = RegistryValue::Sz(NAME_OF_HANJI.to_owned());
    key.RegSetValueEx(Some(VALUE_OF_THE_NAME), name).unwrap();
}

#[test]
fn the_icon_stands_beside_a_name_of_before_when_the_notifier_is_asked_and_not_before() {
    let trial = trial("icon");
    write_the_name_as_a_version_without_an_icon_did(&trial.identity);
    trial.give(3, ["결제", "", "완료"]);
    assert!(!trial.picture().exists());
    assert_eq!(trial.value(VALUE_OF_THE_ICON), None);
    assert_eq!(trial.allowed(), Allowed::NotificationsAndMarks);
    assert!(fs::read(trial.picture()).unwrap() == PICTURE);
    assert_eq!(
        trial.value(VALUE_OF_THE_ICON),
        Some(trial.path_of_the_picture())
    );
}

#[test]
fn notifications_come_without_the_icon_where_its_picture_cannot_be_written() {
    let trial = trial("no-folder");
    fs::write(&trial.folder, "a file in the place of the folder").unwrap();
    assert_eq!(trial.allowed(), Allowed::NotificationsAndMarks);
    assert!(trial.give(3, ["결제", "", "완료"]).is_done);
    assert_eq!(trial.name(), Some(NAME_OF_HANJI.to_owned()));
    assert_eq!(trial.value(VALUE_OF_THE_ICON), None);
    fs::remove_file(&trial.folder).unwrap();
}

#[test]
fn the_icon_of_before_stays_where_the_picture_cannot_be_written_again() {
    let trial = trial("icon-of-before");
    trial.allowed();
    fs::write(trial.picture(), "the picture of another version").unwrap();
    let mut permissions = fs::metadata(trial.picture()).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(trial.picture(), permissions).unwrap();
    assert_eq!(trial.allowed(), Allowed::NotificationsAndMarks);
    assert_eq!(
        trial.value(VALUE_OF_THE_ICON),
        Some(trial.path_of_the_picture())
    );
}

#[test]
fn notifications_come_without_the_icon_where_no_text_is_the_path_of_its_picture() {
    let identity = identity_of("no-text");
    let mut name = folder_of(&identity).into_os_string();
    name.push(OsString::from_wide(&[HALF_OF_A_PAIR]));
    let trial = trial_in(Path::new(&name), &identity, "the-run");
    assert_eq!(trial.allowed(), Allowed::NotificationsAndMarks);
    assert!(trial.picture().exists());
    assert_eq!(trial.name(), Some(NAME_OF_HANJI.to_owned()));
    assert_eq!(trial.value(VALUE_OF_THE_ICON), None);
}

#[test]
fn an_identity_that_is_too_long_for_a_key_is_allowed_nothing() {
    let trial = trial(&"a".repeat(300));
    assert_eq!(trial.allowed(), Allowed::Nothing);
}

#[test]
fn the_app_is_told_that_a_notification_that_windows_refuses_was_not_given() {
    let without_an_identity = trial_of("", "the-run");
    let answer = without_an_identity.give(3, ["결제", "", "완료"]);
    assert_eq!(
        answer,
        Answer {
            number: 3,
            is_done: false
        }
    );
}

#[test]
fn notifications_are_allowed_unless_windows_says_that_they_are_turned_off() {
    assert_eq!(
        allowed_by(Some(NotificationSetting::Enabled)),
        Allowed::NotificationsAndMarks
    );
    let turned_off = [
        NotificationSetting::DisabledForApplication,
        NotificationSetting::DisabledForUser,
        NotificationSetting::DisabledByGroupPolicy,
        NotificationSetting::DisabledByManifest,
    ];
    for setting in turned_off {
        assert_eq!(allowed_by(Some(setting)), Allowed::Nothing);
    }
    assert_eq!(allowed_by(None), Allowed::NotificationsAndMarks);
}

#[test]
fn a_notifier_that_starts_takes_away_what_a_run_before_left() {
    let identity = identity_of("left");
    let mut before = trial_of(&identity, "the-run-before");
    before.give(3, ["결제", "", "완료"]);
    assert_eq!(before.numbers_at_last(&["3"]), ["3"]);
    let still_running = before.notifier.take();
    let after = trial_of(&identity, "the-run-after");
    after.allowed();
    assert_eq!(after.numbers_at_last(&[]), [""; 0]);
    drop(still_running);
}

#[test]
fn a_notifier_that_ends_takes_away_what_it_gave_and_leaves_what_another_gave() {
    let identity = identity_of("two-runs");
    let mut first = trial_of(&identity, "the-first-run");
    let second = trial_of(&identity, "the-second-run");
    first.allowed();
    second.allowed();
    first.give(3, ["결제", "", "완료"]);
    second.give(3, ["배포", "", "완료"]);
    assert_eq!(first.numbers_at_last(&["3", "3"]), ["3", "3"]);
    drop(first.notifier.take());
    let held = held_at_last(&identity, |held| held.len() == 1);
    let [only] = held.as_slice() else {
        panic!("Windows holds {held:?}");
    };
    assert_eq!(only.run, "the-second-run");
    assert_eq!(only.lines, ["배포", "완료"]);
}
