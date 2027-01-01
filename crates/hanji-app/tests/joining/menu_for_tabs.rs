#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::{Act, MenuEntry, MenuLine, Order};
use hanji_configuration::pipe::told::{Clipboard, Key, Modifier, Modifiers, Told};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{Status, StatusRecord};

use crate::menus::{entry, lines_of_the_menu};
use crate::menus_of_commands::last_menu;
use crate::names::field;
use crate::pressed_keys::{command, letter, letter_key, with};
use crate::settings::shown::{are_open, press_the_key_of_the_settings, started_as_shipped};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs, with_a_drawer};

const NAME_OF_THE_MENU: &str = "탭";
const NEW: &str = "새 탭";
const IN_ANOTHER_FOLDER: &str = "다른 폴더에서 새 탭…";
const BEFORE: &str = "이전 탭";
const AFTER: &str = "다음 탭";
const TO_CHECK: &str = "확인할 다음 탭";
const OPENS_THE_DRAWER: &str = "서랍 열기";
const CLOSES_THE_DRAWER: &str = "서랍 닫기";
const RENAME: &str = "이름 바꾸기";
const CLOSE: &str = "닫기";
const EVERY_ITEM: [&str; 8] = [
    NEW,
    IN_ANOTHER_FOLDER,
    BEFORE,
    AFTER,
    TO_CHECK,
    OPENS_THE_DRAWER,
    RENAME,
    CLOSE,
];
const ON_THE_SHOWN_TAB: [&str; 5] = [BEFORE, AFTER, TO_CHECK, OPENS_THE_DRAWER, RENAME];
const LEFT_BRACKET: u16 = 33;
const RIGHT_BRACKET: u16 = 30;
const SHOWN_AT_THE_START: u64 = 2;
const THAT_WAITS: u64 = 4;

fn started_with(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    let mut world = started_as_shipped(tabs, files);
    world.forget_the_messages();
    world
}

fn close_the_window(world: &mut World) {
    world.change_the_window(|window| {
        window.is_visible = false;
        window.is_active = false;
    });
}

fn is_on(world: &World, title: &str) -> bool {
    entry(world, title).is_enabled
}

fn choose(world: &mut World, title: &str) {
    let number = entry(world, title).number;
    world.tell(Told::Chosen(number));
}

fn with_command_and_shift(key: Key) -> Key {
    with(key, &[Modifier::Command, Modifier::Shift])
}

fn that_shows_the_second_of_four() -> World {
    let mut world = started_with(tabs(4), &[]);
    let waits = StatusRecord {
        status: Status::Blocked,
        ..World::record()
    };
    world.report(THAT_WAITS * 10, waits);
    world.press_and_let_go(command("2"));
    assert_eq!(world.shown_tab(), Some(SHOWN_AT_THE_START));
    world
}

#[derive(PartialEq, Debug)]
struct Seen {
    changes: Vec<TabChange>,
    shown: Option<u64>,
    is_a_name_edited: bool,
    menu: Option<Vec<String>>,
}

fn seen(world: &World) -> Seen {
    let menu = last_menu(world);
    Seen {
        changes: changes(world).into_iter().cloned().collect(),
        shown: world.shown_tab(),
        is_a_name_edited: field(world).is_some(),
        menu: menu.map(|lines| lines.into_iter().map(str::to_owned).collect()),
    }
}

fn keys_of_the_items() -> [(&'static str, Key); 8] {
    let bracket = |code, sign| with_command_and_shift(letter_key(code, (sign, sign)));
    [
        (NEW, command("t")),
        (IN_ANOTHER_FOLDER, command("o")),
        (BEFORE, bracket(LEFT_BRACKET, "[")),
        (AFTER, bracket(RIGHT_BRACKET, "]")),
        (TO_CHECK, with_command_and_shift(letter("u"))),
        (OPENS_THE_DRAWER, command("j")),
        (RENAME, with_command_and_shift(letter("r"))),
        (CLOSE, command("w")),
    ]
}

#[test]
fn the_items_stand_in_their_order_with_the_keys_of_the_configuration() {
    let world = started_with(tabs(1), &[]);
    let shown: Vec<Option<(String, String, Modifiers)>> =
        lines_of_the_menu(&world, NAME_OF_THE_MENU)
            .into_iter()
            .map(|line| match line {
                MenuLine::Separator => None,
                MenuLine::Entry(MenuEntry {
                    title,
                    key,
                    modifiers,
                    is_enabled,
                    ..
                }) => {
                    assert!(is_enabled, "{title}");
                    Some((title, key, modifiers))
                }
            })
            .collect();
    let command = &[Modifier::Command][..];
    let with_shift = &[Modifier::Command, Modifier::Shift][..];
    let item = |title: &str, key: &str, held: &[Modifier]| {
        Some((title.to_owned(), key.to_owned(), Modifiers::of(held)))
    };
    assert_eq!(
        shown,
        [
            item(NEW, "t", command),
            item(IN_ANOTHER_FOLDER, "o", command),
            None,
            item(BEFORE, "[", with_shift),
            item(AFTER, "]", with_shift),
            item(TO_CHECK, "u", with_shift),
            None,
            item(OPENS_THE_DRAWER, "j", command),
            item(RENAME, "r", with_shift),
            None,
            item(CLOSE, "w", command),
        ]
    );
}

#[test]
fn an_item_does_what_the_key_that_it_shows_does() {
    let before = seen(&that_shows_the_second_of_four());
    for (title, key) in keys_of_the_items() {
        let mut by_the_menu = that_shows_the_second_of_four();
        let mut by_the_key = that_shows_the_second_of_four();
        choose(&mut by_the_menu, title);
        by_the_key.press_and_let_go(key);
        let after = seen(&by_the_menu);
        assert_eq!(after, seen(&by_the_key), "{title}");
        assert_ne!(after, before, "{title}");
    }
}

#[test]
fn the_item_for_the_next_tab_to_check_passes_over_the_one_that_does_not_wait() {
    let mut world = that_shows_the_second_of_four();
    choose(&mut world, TO_CHECK);
    assert_eq!(world.shown_tab(), Some(THAT_WAITS));
}

#[test]
fn the_item_of_the_drawer_says_what_it_does_now() {
    let mut world = started_with(vec![with_a_drawer(tab(1))], &[]);
    choose(&mut world, CLOSES_THE_DRAWER);
    let closing = TabChange::CloseDrawer { tab: TabNumber(1) };
    assert_eq!(changes(&world), [&closing]);
    world.tell_the_tabs(tabs(1));
    assert!(is_on(&world, OPENS_THE_DRAWER));
}

#[test]
fn an_item_runs_the_command_that_the_person_defined_anew() {
    let init = r#"(define-command 'new-tab (lambda () (open-tab :folder "~/shop")))"#;
    let mut world = started_with(tabs(1), &[("init.scm", init)]);
    choose(&mut world, NEW);
    let [TabChange::Open(asked)] = changes(&world)[..] else {
        panic!("{:?}", changes(&world));
    };
    assert_eq!(asked.folder, "~/shop");
}

#[test]
fn the_items_on_the_shown_tab_are_off_without_one() {
    let world = started_with(Vec::new(), &[]);
    for title in EVERY_ITEM {
        let expected = !ON_THE_SHOWN_TAB.contains(&title);
        assert_eq!(is_on(&world, title), expected, "{title}");
    }
}

#[test]
fn no_item_does_anything_while_the_keys_are_taken() {
    let takers: [fn(&mut World); 2] = [
        |world| {
            world.press_and_let_go(command("v"));
            world.give_the_clipboard(Clipboard::Text("하나\n둘".to_owned()));
        },
        |world| world.press_and_let_go(with_command_and_shift(letter("r"))),
    ];
    for take in takers {
        let mut world = that_shows_the_second_of_four();
        take(&mut world);
        let before = seen(&world);
        for title in EVERY_ITEM {
            assert!(!is_on(&world, title), "{title}");
            choose(&mut world, title);
            assert_eq!(seen(&world), before, "{title}");
        }
    }
}

#[test]
fn the_item_that_closes_closes_the_settings_first() {
    let mut world = started_with(tabs(1), &[]);
    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));
    choose(&mut world, CLOSE);
    assert!(!are_open(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn an_item_follows_the_configuration_that_comes_into_force() {
    let init = r#"(define-command 'new-tab (lambda () (open-tab :folder "~/shop")))
        (bind-key "cmd+n" 'new-tab)"#;
    let mut world = started_with(tabs(1), &[("init.scm", init)]);
    let default = MenuItem::UseTheDefaultConfiguration;
    world.tell(Told::Chosen(default.number()));
    assert_eq!(entry(&world, NEW).key, "t");
    choose(&mut world, NEW);
    let [TabChange::Open(asked)] = changes(&world)[..] else {
        panic!("{:?}", changes(&world));
    };
    assert_eq!(asked.folder, "~/");
}

#[test]
fn a_key_that_an_item_shows_runs_its_command_once() {
    let mut world = started_with(tabs(1), &[]);
    world.press_and_let_go(command("t"));
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}

#[test]
fn the_items_that_open_a_tab_bring_a_closed_window_back() {
    for title in EVERY_ITEM {
        let mut world = that_shows_the_second_of_four();
        close_the_window(&mut world);
        let opens_one = [NEW, IN_ANOTHER_FOLDER].contains(&title);
        assert_eq!(is_on(&world, title), opens_one, "{title}");
        choose(&mut world, title);
        let shows = Order::Act(Act::ShowTheWindow);
        assert_eq!(world.has_told(&shows), opens_one, "{title}");
        let is_a_tab_asked_for = matches!(changes(&world)[..], [TabChange::Open(_)]);
        assert_eq!(is_a_tab_asked_for, title == NEW, "{title}");
        assert_eq!(last_menu(&world).is_some(), title == IN_ANOTHER_FOLDER);
    }
}

#[test]
fn an_item_that_puts_something_into_the_window_brings_it_back() {
    for (item, brings_it_back) in [
        (MenuItem::OpenTheSettings, true),
        (MenuItem::AskAnAgentForTheSettings, true),
        (MenuItem::ChooseTheComputer, true),
        (MenuItem::Paste, true),
        (MenuItem::Find, true),
        (MenuItem::FindACommand, true),
        (MenuItem::OpenTheFileOfTheConfiguration, false),
        (MenuItem::UseTheDefaultConfiguration, false),
        (MenuItem::Quit, false),
        (MenuItem::Copy, false),
        (MenuItem::MakeTheTextLarger, false),
        (MenuItem::CloseTheWindow, false),
    ] {
        let mut world = started_with(tabs(1), &[]);
        close_the_window(&mut world);
        world.tell(Told::Chosen(item.number()));
        let shows = Order::Act(Act::ShowTheWindow);
        assert_eq!(world.has_told(&shows), brings_it_back, "{item:?}");
    }
}

#[test]
fn the_settings_that_were_open_in_a_closed_window_are_open_when_it_comes_back() {
    let mut world = started_with(tabs(1), &[]);
    press_the_key_of_the_settings(&mut world);
    close_the_window(&mut world);
    world.tell(Told::Chosen(MenuItem::OpenTheSettings.number()));
    world.change_the_window(|window| window.is_visible = true);
    assert!(are_open(&world));
}

#[test]
fn of_several_keys_an_item_shows_the_first_of_the_nearest_file() {
    let of_the_init = (
        "init.scm",
        r#"(bind-key "cmd+i" 'new-tab) (bind-key "cmd+e" 'new-tab)"#,
    );
    let of_the_lines = ("hanjirc", "bind cmd+n new-tab");
    for (files, key) in [
        (vec![of_the_init, of_the_lines], "i"),
        (vec![of_the_lines], "n"),
        (vec![], "t"),
    ] {
        let world = started_with(tabs(1), &files);
        assert_eq!(entry(&world, NEW).key, key);
    }
}

#[test]
fn an_item_shows_no_key_that_windows_does_not_have() {
    for init in [
        r#"(bind-key "cmd+opt+n" 'new-tab)"#,
        r#"(bind-key "cmd+ctrl+n" 'new-tab)"#,
    ] {
        let world = started_with(tabs(1), &[("init.scm", init)]);
        let expected = if cfg!(windows) { "t" } else { "n" };
        assert_eq!(entry(&world, NEW).key, expected, "{init}");
    }
}

#[test]
fn an_item_shows_the_key_that_the_person_bound_to_its_command_alone() {
    let command = &[Modifier::Command][..];
    for (init, title, key, held) in [
        (r#"(bind-key "cmd+n" 'new-tab)"#, NEW, "n", command),
        (r#"(bind-key "cmd+9" 'new-tab)"#, NEW, "9", command),
        (r#"(bind-key "cmd+;" 'new-tab)"#, NEW, ";", command),
        (r#"(bind-key "cmd+up" 'new-tab)"#, NEW, "t", command),
        (r#"(bind-key "cmd+t" 'select-tab-at 1)"#, NEW, "", &[]),
        (r#"(bind-key "cmd+e" 'close-tab 3)"#, CLOSE, "w", command),
        (
            r#"(bind-key "f5" 'select-tab-after)"#,
            AFTER,
            "]",
            &[Modifier::Command, Modifier::Shift],
        ),
        (
            r#"(bind-key "f5" 'select-tab-after) (unbind-key "cmd+shift+]")"#,
            AFTER,
            "",
            &[],
        ),
        (
            r#"(bind-key "ctrl+space" 'select-tab-after)"#,
            AFTER,
            " ",
            &[Modifier::Control],
        ),
    ] {
        let world = started_with(tabs(1), &[("init.scm", init)]);
        let shown = entry(&world, title);
        let expected = (key, Modifiers::of(held));
        assert_eq!((shown.key.as_str(), shown.modifiers), expected, "{init}");
    }
}

#[test]
fn an_item_without_its_key_still_runs_its_command() {
    let init = r#"(bind-key "cmd+t" 'select-tab-at 1)"#;
    let mut world = started_with(tabs(1), &[("init.scm", init)]);
    choose(&mut world, NEW);
    assert!(matches!(changes(&world)[..], [TabChange::Open(_)]));
}
