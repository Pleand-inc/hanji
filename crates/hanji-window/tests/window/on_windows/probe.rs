#![cfg(test)]

use std::process;
use std::thread;
use std::time::Duration;

use hanji_window::windows::notifier::{IDENTITY_OF_HANJI, key_of};
use hanji_window::windows::taskbar::set_the_disc;
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::core::HSTRING;
use winsafe::prelude::Handle;
use winsafe::{HKEY, HWND, RegistryValue, co};

fn setting_of(identity: &str) -> String {
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(identity));
    match notifier {
        Ok(notifier) => format!("{:?}", notifier.Setting()),
        Err(cause) => format!("no notifier: {cause:?}"),
    }
}

fn shown_under(identity: &str) -> String {
    let document = XmlDocument::new().unwrap();
    document
        .LoadXml(&HSTRING::from(
            "<toast><visual><binding template=\"ToastGeneric\"><text>a</text></binding></visual></toast>",
        ))
        .unwrap();
    let toast = ToastNotification::CreateToastNotification(&document).unwrap();
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(identity));
    match notifier {
        Ok(notifier) => format!("{:?}", notifier.Show(&toast)),
        Err(cause) => format!("no notifier: {cause:?}"),
    }
}

fn write_the_name(identity: &str) -> String {
    let made = HKEY::CURRENT_USER.RegCreateKeyEx(
        &key_of(identity),
        None,
        co::REG_OPTION::NON_VOLATILE,
        co::KEY::SET_VALUE,
        None,
    );
    match made {
        Ok((key, _)) => format!(
            "{:?}",
            key.RegSetValueEx(Some("DisplayName"), RegistryValue::Sz("hanji".to_owned()))
        ),
        Err(cause) => format!("no key: {cause:?}"),
    }
}

#[test]
fn probe_of_what_the_computer_of_the_run_answers() {
    let fresh = format!("hanji.probe-{}", process::id());
    let shown_first = format!("hanji.probe-shown-first-{}", process::id());
    let long = "a".repeat(300);
    let mut seen = vec![
        format!("setting of hanji: {}", setting_of(IDENTITY_OF_HANJI)),
        format!("fresh, before the name: {}", setting_of(&fresh)),
        format!("fresh, the name: {}", write_the_name(&fresh)),
        format!("fresh, after the name: {}", setting_of(&fresh)),
    ];
    thread::sleep(Duration::from_secs(3));
    seen.push(format!("fresh, 3 seconds later: {}", setting_of(&fresh)));
    seen.push(format!("fresh, shown: {}", shown_under(&fresh)));
    seen.push(format!("fresh, after the show: {}", setting_of(&fresh)));
    seen.push(format!("shown first: {}", shown_under(&shown_first)));
    seen.push(format!(
        "shown first, the name: {}",
        write_the_name(&shown_first)
    ));
    seen.push(format!(
        "shown first, after the name: {}",
        setting_of(&shown_first)
    ));
    seen.push(format!("empty: {} / {}", setting_of(""), shown_under("")));
    seen.push(format!(
        "long: {} / {}",
        setting_of(&long),
        shown_under(&long)
    ));
    seen.push(format!(
        "a space: {} / {}",
        setting_of("a b"),
        shown_under("a b")
    ));
    seen.push(format!(
        "disc of no window: {:?}",
        set_the_disc(&HWND::NULL, 2).is_ok()
    ));
    seen.push(format!(
        "front window: {:?}",
        HWND::GetForegroundWindow().map(|window| window.GetWindowText())
    ));
    let history = ToastNotificationManager::History().unwrap();
    for identity in [
        fresh.as_str(),
        shown_first.as_str(),
        "",
        long.as_str(),
        "a b",
    ] {
        seen.push(format!(
            "cleared {:?}",
            history.ClearWithId(&HSTRING::from(identity)).is_ok()
        ));
        HKEY::CURRENT_USER
            .RegDeleteTree(Some(&key_of(identity)))
            .unwrap_or_default();
    }
    panic!("{seen:#?}");
}
