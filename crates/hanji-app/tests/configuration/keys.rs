#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::told::{Key, Modifiers};
use hanji_lisp::{Data, Kind};

use crate::world::{World, failure_of, key};

const NAMED: [(&str, u16); 14] = [
    ("enter", 0x24),
    ("tab", 0x30),
    ("space", 0x31),
    ("escape", 0x35),
    ("backspace", 0x33),
    ("delete", 0x75),
    ("up", 0x7E),
    ("down", 0x7D),
    ("left", 0x7B),
    ("right", 0x7C),
    ("home", 0x73),
    ("end", 0x77),
    ("page-up", 0x74),
    ("page-down", 0x79),
];
const FUNCTION_KEYS: [u16; 20] = [
    0x7A, 0x78, 0x63, 0x76, 0x60, 0x61, 0x62, 0x64, 0x65, 0x6D, 0x67, 0x6F, 0x69, 0x6B, 0x71, 0x6A,
    0x40, 0x4F, 0x50, 0x5A,
];
const COMMAND: Modifiers = Modifiers(0x10_0000);

#[test]
fn a_key_runs_its_command_with_its_argument() {
    let world = World::with(
        "(define-command 'select-tab-at (lambda (place) place))
         (bind-key \"cmd+1\" 'select-tab-at 1)",
    );

    assert_eq!(
        world.runtime.order_of(&key("cmd+1")),
        Some(Order {
            command: "select-tab-at".to_owned(),
            arguments: vec![Data::Integer(1)],
        })
    );
}

#[test]
fn a_default_key_is_taken_away() {
    let mut world = World::with("(unbind-key \"cmd+t\")");

    assert!(!world.press("cmd+t"));
    assert_eq!(world.requests(), []);
}

#[test]
fn a_key_that_nothing_binds_is_not_unbound() {
    let failure = failure_of("(unbind-key \"cmd+opt+y\")");

    assert_eq!(failure.kind, Kind::Value);
    assert_eq!((failure.place.line, failure.place.column), (1, 1));
}

#[test]
fn a_key_is_not_bound_and_unbound_by_the_user() {
    for written in ["cmd+t", "cmd+r"] {
        let failure = failure_of(&format!(
            "(bind-key \"{written}\" 'new-tab)\n(unbind-key \"{written}\")"
        ));

        assert_eq!(failure.kind, Kind::Duplicate);
        let text = failure.to_string();
        assert!(text.contains("init.scm:1:1"), "{text}");
        assert!(text.contains("init.scm:2:"), "{text}");
    }
}

#[test]
fn the_order_of_the_modifiers_makes_no_other_key() {
    let failure =
        failure_of("(bind-key \"shift+cmd+d\" 'new-tab) (bind-key \"cmd+shift+d\" 'new-tab)");

    assert_eq!(failure.kind, Kind::Duplicate);
}

#[test]
fn a_plain_key_needs_a_modifier() {
    for written in ["a", "shift+enter"] {
        let failure = failure_of(&format!("(bind-key \"{written}\" 'new-tab)"));

        assert_eq!(failure.kind, Kind::Value);
        for modifier in ["`cmd`", "`ctrl`", "`opt`"] {
            assert!(failure.to_string().contains(modifier), "{failure}");
        }
    }
}

fn runs_with(written: &str, pressed: &Key) -> bool {
    let world = World::with(&format!("(bind-key \"{written}\" 'close-shown)"));
    world.runtime.binds(pressed)
}

#[test]
fn each_key_that_can_be_named_runs_its_command() {
    for written in ["cmd+7", "cmd+["] {
        assert!(runs_with(written, &key(written)), "{written}");
    }
    for (name, code) in NAMED {
        let pressed = Key {
            code,
            modifiers: COMMAND,
            ..key("f1")
        };
        assert!(runs_with(&format!("cmd+{name}"), &pressed), "{name}");
    }
    for (number, code) in (1..).zip(FUNCTION_KEYS) {
        let pressed = Key { code, ..key("f1") };
        assert!(runs_with(&format!("f{number}"), &pressed), "f{number}");
    }
}

#[test]
fn the_sign_plus_and_a_key_with_shift_are_bound() {
    let world =
        World::with("(bind-key \"cmd++\" 'new-tab) (bind-key \"cmd+shift+1\" 'close-shown)");
    let command_of = |written: &str| world.runtime.order_of(&key(written)).unwrap().command;

    assert_eq!(command_of("cmd++"), "new-tab");
    assert_eq!(command_of("cmd+shift+1"), "close-shown");
}

#[test]
fn a_modifier_of_another_program_is_named() {
    let failure = failure_of("(bind-key \"super+t\" 'new-tab)");

    assert_eq!(failure.kind, Kind::Value);
    for word in ["`super`", "`cmd`", "`ctrl`", "`opt`", "`shift`"] {
        assert!(failure.to_string().contains(word), "{failure}");
    }
}

#[test]
fn a_function_key_needs_no_modifier() {
    let world = World::with("(bind-key \"f5\" 'new-tab)");

    assert_eq!(
        world.runtime.order_of(&key("f5")).unwrap().command,
        "new-tab"
    );
}

#[test]
fn the_app_keeps_the_key_that_ends_it() {
    for (form, column_of_the_key) in [
        ("(bind-key \"cmd+q\" 'new-tab)", 11),
        ("(unbind-key \"cmd+q\")", 13),
    ] {
        let failure = failure_of(form);

        assert_eq!(failure.kind, Kind::Value);
        let place = (failure.place.line, failure.place.column);
        assert_eq!(place, (1, column_of_the_key), "{failure}");
        assert!(failure.message.contains("the app keeps"), "{failure}");
    }
}
