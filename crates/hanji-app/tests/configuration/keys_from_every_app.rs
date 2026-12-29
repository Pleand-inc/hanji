#![cfg(test)]

use std::slice;

use hanji_configuration::pipe::order::{BoundTo, KeyFromEveryApp};
use hanji_configuration::pipe::told::{Modifier, Modifiers};
use hanji_configuration::request::Act;
use hanji_lisp::Kind;

use crate::world::{World, at, failure_of, key};

const CODE_OF_ENTER: u16 = 0x24;
const CODE_OF_F5: u16 = 0x60;
const REFUSED: [(&str, &str); 7] = [
    ("global:a", "needs `cmd`, `ctrl` or `opt`"),
    ("global:super+t", "`super`"),
    ("everywhere:cmd+t", "`everywhere:`"),
    ("global:cmd+q", "the app keeps"),
    ("ctrl+global:enter", "`global:enter`"),
    ("global:cmd+", "no key stands after `cmd+`"),
    ("global:", "no key stands after `global:`"),
];

fn bind(key: &str) -> String {
    format!("(bind-key \"{key}\" 'toggle-quick-terminal)")
}

fn line(key: &str) -> String {
    format!("bind {key} toggle-quick-terminal")
}

fn with_the_file(init: &str) -> World {
    let world = World::of_hanji(&[("init.scm", init)]);
    assert_eq!(world.notices(), [""; 0], "{init}");
    world
}

fn with_the_lines(lines: &str) -> World {
    World::of_hanji(&[("hanjirc", lines)])
}

fn with_both_ways_to_bind(key: &str) -> [World; 2] {
    let by_a_line = with_the_lines(&line(key));
    assert_eq!(by_a_line.left_out(), [], "{key}");
    [with_the_file(&bind(key)), by_a_line]
}

fn taken(world: &World) -> Vec<KeyFromEveryApp> {
    world.runtime.layers().keys_from_every_app()
}

fn written(world: &World) -> Vec<String> {
    taken(world).into_iter().map(|key| key.written).collect()
}

fn key_from_every_app((written, key): (&str, BoundTo), held: &[Modifier]) -> KeyFromEveryApp {
    KeyFromEveryApp {
        written: written.to_owned(),
        modifiers: Modifiers::of(held),
        key,
    }
}

#[test]
fn a_key_is_told_with_its_modifiers_and_as_it_is_written() {
    let enter = BoundTo::Code(CODE_OF_ENTER);
    let letter = BoundTo::Sign("k".to_owned());
    let wanted = [
        key_from_every_app(
            ("global:opt+ctrl+enter", enter),
            &[Modifier::Control, Modifier::Option],
        ),
        key_from_every_app(
            ("global:cmd+shift+K", letter),
            &[Modifier::Command, Modifier::Shift],
        ),
        key_from_every_app(("global:f5", BoundTo::Code(CODE_OF_F5)), &[]),
    ];
    for wanted in wanted {
        for world in with_both_ways_to_bind(&wanted.written) {
            assert_eq!(taken(&world), slice::from_ref(&wanted));
        }
    }
}

#[test]
fn each_default_key_does_what_it_did_beside_a_key_from_every_app() {
    let default = World::of_hanji(&[]);
    for world in with_both_ways_to_bind("global:ctrl+opt+enter") {
        let bindings = &default.runtime.layers().default.definitions.bindings;
        for binding in bindings {
            let order = world.runtime.layers().order_of(binding.key);
            assert_eq!(order, default.runtime.layers().order_of(binding.key));
        }
    }
}

#[test]
fn another_command_is_refused_at_its_name() {
    let failure = failure_of("(bind-key \"global:ctrl+opt+t\" 'new-tab)");
    assert_eq!(failure.kind, Kind::Value);
    assert_eq!((failure.place.line, failure.place.column), (1, 31));
    assert!(
        failure.message.contains("`toggle-quick-terminal`"),
        "{failure}"
    );

    for command in ["new-tab", "no-such-command"] {
        let world = with_the_lines(&format!("bind global:ctrl+opt+t {command}"));
        assert_eq!(world.left_out(), [at("hanjirc:1:24", Kind::Value)]);
        let left_out = world.runtime.layers().lines.left_out().next().unwrap();
        assert_eq!(left_out.failure.message, failure.message);
    }
}

#[test]
fn an_argument_is_refused() {
    let failure = failure_of("(bind-key \"global:f5\" 'toggle-quick-terminal 1)");
    assert_eq!(failure.kind, Kind::Arguments);

    let world = with_the_lines("bind global:f5 toggle-quick-terminal 1");
    assert_eq!(world.left_out(), [at("hanjirc:1:1", Kind::Arguments)]);
}

#[test]
fn a_key_that_cannot_be_one_is_refused_at_the_key() {
    for (key, told) in REFUSED {
        let failure = failure_of(&bind(key));
        assert_eq!(failure.kind, Kind::Value, "{key}");
        assert_eq!((failure.place.line, failure.place.column), (1, 11), "{key}");
        assert!(failure.message.contains(told), "{failure}");

        let world = with_the_lines(&line(key));
        assert_eq!(world.left_out(), [at("hanjirc:1:6", Kind::Value)], "{key}");
    }
}

#[test]
fn a_colon_after_the_modifiers_is_a_sign() {
    let world = World::with("(bind-key \"cmd+:\" 'new-tab)");
    assert!(world.runtime.binds(&key("cmd+:")));

    let colon = BoundTo::Sign(":".to_owned());
    let wanted = key_from_every_app(("global:cmd+:", colon), &[Modifier::Command]);
    let world = with_the_file(&bind("global:cmd+:"));
    assert_eq!(taken(&world), [wanted]);
}

#[test]
fn a_key_with_the_prefix_and_without_it_is_set_twice() {
    let failure = failure_of(&format!(
        "{}\n(bind-key \"ctrl+opt+t\" 'new-tab)",
        bind("global:ctrl+opt+T")
    ));
    assert_eq!(failure.kind, Kind::Duplicate);
    let first = failure.first_set_at.clone().unwrap();
    assert_eq!((first.line, failure.place.line), (1, 2));

    let lines = format!("{}\nbind ctrl+opt+t new-tab", line("global:ctrl+opt+T"));
    let world = with_the_lines(&lines);
    assert_eq!(world.left_out(), [at("hanjirc:2:6", Kind::Duplicate)]);
    let left_out = world.runtime.layers().lines.left_out().next().unwrap();
    let first = left_out.failure.first_set_at.as_ref().unwrap();
    assert_eq!(first.to_string(), "hanjirc:1:6");
    assert_eq!(written(&world), ["global:ctrl+opt+T"]);
}

#[test]
fn a_default_key_becomes_one_from_every_app_and_opens_no_drawer() {
    for mut world in with_both_ways_to_bind("global:cmd+j") {
        assert_eq!(written(&world), ["global:cmd+j"]);
        assert!(world.runtime.is_from_every_app(&key("cmd+j")));
        assert!(!world.runtime.is_from_every_app(&key("cmd+t")));

        world.forget();
        world.press("cmd+j");
        assert_eq!(world.requests(), []);
    }
}

#[test]
fn a_default_key_is_taken_away_with_the_prefix() {
    let by_a_line = with_the_lines("unbind global:cmd+t");
    assert_eq!(by_a_line.left_out(), []);
    for mut world in [with_the_file("(unbind-key \"global:cmd+t\")"), by_a_line] {
        assert!(!world.press("cmd+t"));
        assert_eq!(world.requests(), []);
        assert_eq!(taken(&world), []);
    }
}

#[test]
fn no_key_is_taken_from_every_app_until_one_is_set() {
    for lines in ["", "bind cmd+k toggle-quick-terminal"] {
        assert_eq!(taken(&with_the_lines(lines)), []);
    }
}

#[test]
fn the_command_shows_or_hides_the_quick_terminal() {
    for mut world in with_both_ways_to_bind("cmd+k") {
        world.forget();
        assert!(world.press("cmd+k"));
        assert_eq!(world.acts(), [Act::ShowOrHideTheQuickTerminal]);
        assert_eq!(world.requests(), []);
    }
}
