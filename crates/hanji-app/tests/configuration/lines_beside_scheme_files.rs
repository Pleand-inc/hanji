#![cfg(test)]

use hanji_configuration::description::CursorShape;
use hanji_configuration::keys::Combination;
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::loaded::left_out_without_the_scheme_files;
use hanji_configuration::names::PartName;
use hanji_configuration::tree::Length;
use hanji_lisp::Kind;
use hanji_protocol::numbers::TabNumber;

use crate::drawing::shipped_by_hanji;
use crate::world::{World, at, failure_of, language, places_and_kinds, read_of_the_user};

const REVIEW: &str = "(define-command 'review (lambda () (log-message \"review\")))";

fn world_with((init, lines): (&str, &str)) -> World {
    World::of_hanji(&[("init.scm", init), ("hanjirc", lines)])
}

fn the_line_left_out(world: &World) -> LeftOut {
    let left_out: Vec<LeftOut> = world.runtime.layers().lines.left_out().cloned().collect();
    let [left_out] = left_out.as_slice() else {
        panic!("{left_out:?}");
    };
    left_out.clone()
}

fn assert_the_duplicate(world: &World, [first, second]: [&str; 2]) {
    let failure = the_line_left_out(world).failure;
    assert_eq!(failure.kind, Kind::Duplicate);
    assert_eq!(failure.place.to_string(), second);
    let first_set_at = failure.first_set_at.map(|place| place.to_string());
    assert_eq!(first_set_at.as_deref(), Some(first));
}

fn command_of(world: &World, written: &str) -> String {
    let key = Combination::written(written).unwrap();
    world
        .runtime
        .layers()
        .order_of(key)
        .unwrap()
        .command
        .clone()
}

#[test]
fn an_option_of_a_scheme_file_is_not_set_by_a_line() {
    let world = world_with((
        "(set-options! :font-size 14)",
        "set font-size 15\nset cursor-shape bar",
    ));

    assert_the_duplicate(&world, ["init.scm:1:1", "hanjirc:1:5"]);
    let options = &world.runtime.layers().options;
    assert_eq!(options.font_size, Some(14.0));
    assert_eq!(options.cursor_shape, Some(CursorShape::Bar));
}

#[test]
fn an_option_of_a_loaded_file_is_told_with_its_place_there() {
    let world = World::of_hanji(&[
        ("init.scm", "(load \"look/fonts.scm\")"),
        (
            "look/fonts.scm",
            "\n(set-options! :font-families '(\"Menlo\"))",
        ),
        ("hanjirc", "set font-families Hack"),
    ]);

    assert_the_duplicate(&world, ["look/fonts.scm:2:1", "hanjirc:1:5"]);
}

#[test]
fn an_option_that_was_chosen_in_the_settings_is_not_set_by_a_line() {
    let world = World::of_hanji(&[
        ("settings.scm", "(set-options! :font-size 16)"),
        ("hanjirc", "set font-size 15"),
    ]);

    assert_the_duplicate(&world, ["settings.scm:1:1", "hanjirc:1:5"]);
    assert_eq!(world.runtime.layers().options.font_size, Some(16.0));
}

#[test]
fn a_key_of_a_scheme_file_is_neither_bound_nor_taken_away_by_a_line() {
    for ((init, lines), command) in [
        (
            ("(bind-key \"cmd+r\" 'new-tab)", "bind cmd+r review"),
            "new-tab",
        ),
        (("(bind-key \"cmd+o\" 'review)", "unbind cmd+o"), "review"),
    ] {
        let init = format!("{init} {REVIEW}");

        let world = world_with((&init, lines));

        let key = lines.split(' ').nth(1).unwrap();
        let place = format!("hanjirc:1:{}", lines.find(key).unwrap() + 1);
        let first = the_line_left_out(&world).failure.first_set_at.unwrap();
        assert_the_duplicate(&world, [&first.to_string(), &place]);
        assert_eq!((first.file.as_str(), first.line), ("init.scm", 1));
        assert_eq!(command_of(&world, key), command);
    }
}

#[test]
fn a_table_of_either_appearance_sets_each_colour_of_the_terminals() {
    for option in [":light-colors", ":dark-colors"] {
        let init = format!("(set-options! {option} (table :foreground \"#222222\"))");

        let world = world_with((&init, "set terminal-background #101010"));

        assert_the_duplicate(&world, ["init.scm:1:1", "hanjirc:1:5"]);
    }
}

#[test]
fn a_colour_of_a_look_is_left_out_beside_a_table_and_its_size_is_applied() {
    let world = World::of_hanji(&[
        (
            "init.scm",
            "(set-options! :dark-colors (table :foreground \"#dddddd\"))",
        ),
        ("hanjirc", "look paper"),
        (
            "looks/paper",
            "set terminal-background #101010\nset size-row 54",
        ),
    ]);

    assert_the_duplicate(&world, ["init.scm:1:1", "looks/paper:1:5"]);
    let list = world.runtime.trees().of(PartName::AgentList).unwrap();
    let mut rows = list.nodes().iter();
    let row = rows.find(|node| node.moves_tab == Some(TabNumber(1)));
    assert_eq!(row.unwrap().style.height, Some(Length::Points(54.0)));
}

#[test]
fn a_command_that_does_not_exist_has_the_fault_of_a_scheme_file_and_the_nearest_name() {
    let world = world_with((REVIEW, "bind cmd+r reveiw"));

    let left_out = the_line_left_out(&world);
    let of_a_scheme_file = failure_of(&format!("{REVIEW} (bind-key \"cmd+r\" 'reveiw)"));
    let told = |failure: &hanji_lisp::Failure| (failure.kind, failure.found.clone());
    assert_eq!(told(&left_out.failure), told(&of_a_scheme_file));
    assert_eq!(left_out.failure.place.to_string(), "hanjirc:1:12");
    assert_eq!(left_out.nearest.as_deref(), Some("review"));
    assert!(left_out.failure.expected.contains("`review`"));
}

#[test]
fn a_count_of_arguments_that_the_command_does_not_take_is_a_fault() {
    for lines in ["bind cmd+k new-tab 1", "bind cmd+k select-tab-at"] {
        let world = world_with(("", lines));

        assert_eq!(world.left_out(), [at("hanjirc:1:1", Kind::Arguments)]);
    }
}

#[test]
fn a_key_that_cannot_be_bound_has_the_fault_of_a_scheme_file() {
    for key in ["a", "super+t", "cmd+q"] {
        let world = world_with(("", &format!("bind {key} new-tab")));

        let of_a_line = the_line_left_out(&world).failure;
        let of_a_scheme_file = failure_of(&format!("(bind-key \"{key}\" 'new-tab)"));
        assert_eq!(of_a_line.place.to_string(), "hanjirc:1:6");
        assert_eq!(
            (of_a_line.kind, of_a_line.message, of_a_line.expected),
            (
                of_a_scheme_file.kind,
                of_a_scheme_file.message,
                of_a_scheme_file.expected
            )
        );
    }
}

#[test]
fn a_key_that_nothing_binds_is_not_taken_away() {
    let world = world_with(("", "unbind cmd+opt+y"));

    assert_eq!(world.left_out(), [at("hanjirc:1:8", Kind::Value)]);
}

#[test]
fn lines_beside_scheme_files_that_do_not_work_are_told_without_what_rests_on_these() {
    let lines = "set font-size 15\nset font-sise 15\nbind cmd+r review\nbind cmd+k new-tab 1\n\
                 bind cmd+q new-tab\nunbind cmd+opt+y\nlook paper";
    let read = read_of_the_user(&[
        ("init.scm", "(set-options! :font-size 14"),
        ("hanjirc", lines),
        ("looks/paper", "set size-row 50%"),
    ])
    .unwrap();
    assert!(read.loading.is_err());

    let shipped = shipped_by_hanji();
    let left_out = left_out_without_the_scheme_files(&read.lines, (&language(), &shipped)).unwrap();

    assert_eq!(
        places_and_kinds(&left_out),
        [
            at("hanjirc:2:5", Kind::UnknownName),
            at("hanjirc:4:1", Kind::Arguments),
            at(
                "hanjirc:5:6",
                failure_of("(bind-key \"cmd+q\" 'new-tab)").kind
            ),
            at("hanjirc:6:8", Kind::Value),
            at("looks/paper:1:14", Kind::Value),
        ]
    );
}
