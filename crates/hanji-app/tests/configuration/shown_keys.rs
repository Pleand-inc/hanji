#![cfg(test)]

use hanji_configuration::keys::Combination;
use hanji_configuration::shown_keys::ShownKey;
use hanji_lisp::Data;

use crate::world::{World, command_with, failure_of, part_with, text};

fn shown(written: &str) -> ShownKey {
    ShownKey::of(Combination::written(written).unwrap()).unwrap()
}

fn key_of(command: &str, binds: &str) -> String {
    let asks = command_with(&format!("(set-value! 'seen (key-of '{command}))"));
    let mut world = World::of_hanji(&[("init.scm", &format!("{asks} {binds}"))]);

    world.run("go");

    let Data::Text(key) = world.seen() else {
        panic!("{command}: {}", world.failure());
    };
    key
}

fn on_this_system([on_macos, on_windows]: [&str; 2]) -> &str {
    if cfg!(windows) { on_windows } else { on_macos }
}

#[test]
fn a_key_is_written_with_the_signs_of_macos_and_with_the_names_of_windows() {
    for (key, on_macos, on_windows) in [
        ("cmd+n", "⌘N", Some("Ctrl+Shift+N")),
        ("cmd+shift+n", "⇧⌘N", Some("Ctrl+Alt+Shift+N")),
        ("ctrl+n", "⌃N", Some("Ctrl+N")),
        ("ctrl+opt+n", "⌃⌥N", Some("Ctrl+Alt+N")),
        ("ctrl+space", "⌃Space", Some("Ctrl+Space")),
        ("cmd+,", "⌘,", Some("Ctrl+Shift+,")),
        ("ctrl+cmd+n", "⌃⌘N", None),
        ("ctrl+shift+n", "⌃⇧N", None),
    ] {
        let shown = shown(key);

        assert_eq!(shown.on_macos(), on_macos, "{key}");
        assert_eq!(shown.on_windows().as_deref(), on_windows, "{key}");
    }
}

#[test]
fn a_command_gives_the_key_that_the_person_bound_to_it() {
    for (bound, wanted) in [
        ("cmd+n", ["⌘N", "Ctrl+Shift+N"]),
        ("ctrl+opt+n", ["⌃⌥N", "Ctrl+Alt+N"]),
        ("ctrl+space", ["⌃Space", "Ctrl+Space"]),
    ] {
        let key = key_of("new-tab", &format!("(bind-key \"{bound}\" 'new-tab)"));

        assert_eq!(key, on_this_system(wanted), "{bound}");
    }
}

#[test]
fn the_settings_have_the_key_of_their_item_until_another_command_takes_it() {
    for (binds, wanted) in [
        ("", ["⌘,", "Ctrl+Shift+,"]),
        (
            "(bind-key \"cmd+;\" 'open-settings)",
            ["⌘;", "Ctrl+Shift+;"],
        ),
        ("(bind-key \"cmd+,\" 'new-tab)", ["", ""]),
    ] {
        let key = key_of("open-settings", binds);

        assert_eq!(key, on_this_system(wanted), "{binds}");
    }
}

#[test]
fn a_command_that_no_key_runs_alone_gives_no_key() {
    assert_eq!(key_of("choose-tab-folder", ""), "");
    let with_a_value = "(bind-key \"cmd+y\" 'open-tab-in \"~/shop\")";
    assert_eq!(key_of("open-tab-in", with_a_value), "");
}

#[test]
fn a_part_that_names_no_command_fails_with_the_error_of_a_click() {
    let of_the_key = failure_of(&part_with("(text (key-of 'nwe-tab))"));
    let of_a_click = failure_of(&part_with("(row :on-click '(nwe-tab))"));

    assert_eq!(of_the_key.kind, of_a_click.kind);
    assert_eq!(of_the_key.message, of_a_click.message);
    assert!(of_the_key.expected.contains("`new-tab`"), "{of_the_key}");
}

#[test]
fn a_part_shows_the_key_that_came_into_force_last() {
    let list = part_with("(text (key-of 'new-tab))");
    let mut world = World::with(&list);
    assert_eq!(world.list(), [on_this_system(["⌘T", "Ctrl+Shift+T"])]);

    world.save(&format!("{list} (bind-key \"cmd+n\" 'new-tab)"));

    assert_eq!(world.list(), [on_this_system(["⌘N", "Ctrl+Shift+N"])]);
}

#[test]
fn a_command_gets_the_key_as_a_part_does() {
    let mut world = World::with_the_command("(set-value! 'seen (key-of 'new-tab))");

    world.run("go");

    assert_eq!(world.seen(), text(on_this_system(["⌘T", "Ctrl+Shift+T"])));
}
