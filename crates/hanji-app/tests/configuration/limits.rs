#![cfg(test)]

use hanji_app::configuration::request::{Act, TabRequest};
use hanji_protocol::numbers::TabNumber;

use crate::world::{World, command_with, part_with};

const SIXTEEN_LETTERS: &str = "0123456789abcdef";
const LONGEST_LINE_OF_AN_ERROR: usize = 400;
const KIBIBYTE: usize = 1_024;

fn string_of_8_mebibytes() -> String {
    format!(
        "(let grow ((text \"{SIXTEEN_LETTERS}\") (left 16))
           (if (= left 0)
             (string-append text text text text text text text text)
             (grow (string-append text text) (- left 1))))"
    )
}

#[test]
fn a_large_value_in_an_error_is_in_neither_the_notice_nor_the_log() {
    for (call, beginning_of_the_value) in [
        (
            format!("(error {})", string_of_8_mebibytes()),
            SIXTEEN_LETTERS,
        ),
        ("(raise (iota 100000))".to_owned(), "0 1 2 3"),
    ] {
        let mut world = World::with_the_command(&call);
        world.forget();

        world.run("go");

        let failure = world.failure();
        assert!(failure.contains(": value: "), "{failure}");
        assert!(failure.contains("64 KiB"), "{failure}");
        let told = [world.notices(), world.log()].concat();
        assert_eq!(told.len(), 2, "{told:?}");
        for text in told {
            assert!(text.len() < LONGEST_LINE_OF_AN_ERROR, "{text}");
            assert!(!text.contains(beginning_of_the_value), "{text}");
        }
    }
}

#[test]
fn a_large_value_that_was_found_is_in_neither_the_notice_nor_the_log() {
    let long_name = "a".repeat(100 * KIBIBYTE);
    for (call, kind) in [
        (format!("(+ 1 {})", string_of_8_mebibytes()), "type"),
        ("(+ 1 (iota 100000))".to_owned(), "type"),
        ("(get (table) name)".to_owned(), "value"),
    ] {
        let mut world = World::with(&format!(
            "(define name ':{long_name})\n{}",
            command_with(&call)
        ));
        world.forget();

        world.run("go");

        assert!(
            world.failure().contains(&format!(": {kind}: ")),
            "{}",
            world.failure()
        );
        let told = [world.notices(), world.log()].concat();
        assert_eq!(told.len(), 2);
        let longest = told.iter().map(String::len).max();
        assert!(longest <= Some(64 * KIBIBYTE), "{call}: {longest:?}");
    }
}

#[test]
fn a_command_past_the_limit_of_memory_leaves_the_trees_and_the_keys() {
    let mut world = World::with(&format!(
        "(define-command 'grow
           (lambda () (let on ((text \"{SIXTEEN_LETTERS}\")) (on (string-append text text)))))
         (define-command 'show-the-last (lambda () (select-tab 3)))
         (bind-key \"cmd+g\" 'grow)
         (bind-key \"cmd+3\" 'show-the-last)
         {}",
        part_with("(text \"mine\")")
    ));
    let trees = world.runtime.trees().clone();

    world.press("cmd+g");

    assert_eq!(world.count_in_the_log(": limit-memory: "), 1);
    assert_eq!(world.runtime.trees(), &trees);
    for key in ["cmd+3", "cmd+t", "cmd+w", "cmd+g"] {
        assert!(world.press(key), "{key}");
    }
    let shown = [
        Act::ShowTheTab(TabNumber(3)),
        Act::ShowTheNewTab(TabNumber(100)),
    ];
    assert_eq!(world.acts(), shown);
    let closes_the_new_tab = TabRequest::Close {
        tab: TabNumber(100),
        is_confirmed: false,
    };
    assert_eq!(world.requests().last(), Some(&closes_the_new_tab));
    assert_eq!(world.count_in_the_log(": limit-memory: "), 2);
}
