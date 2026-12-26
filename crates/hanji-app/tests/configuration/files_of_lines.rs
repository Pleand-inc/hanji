#![cfg(test)]

use std::cell::RefCell;

use hanji_configuration::keys::Combination;
use hanji_configuration::layers::Layers;
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::loaded::layers_of;
use hanji_configuration::loading::ReadFiles;
use hanji_lisp::{Content, Kind};

use crate::drawing::shipped_by_hanji;
use crate::world::{World, at, language, order};

const MEBIBYTE: usize = 1_024 * 1_024;
const A_KEY: &str = "(bind-key \"cmd+k\" 'new-tab)";
const A_SIZE: &str = "set font-size 15";

fn text(text: &str) -> Content {
    Content::Bytes(text.as_bytes().to_vec())
}

fn no_utf_8() -> Content {
    Content::Bytes(b"set font-size 15\nset \xff".to_vec())
}

fn larger_than_a_file_may_be() -> [Content; 2] {
    let rows = "\n".repeat(MEBIBYTE + 1);
    [Content::TooLarge, text(&rows)]
}

fn not_readable() -> Content {
    Content::NotRead("permission denied".to_owned())
}

fn read(files: &[(&str, Content)]) -> ReadFiles {
    let content_of = |name: &str| {
        let mut files = files.iter();
        let held = files.find(|(held, _)| *held == name);
        held.map_or(Content::Missing, |(_, content)| content.clone())
    };
    let is_there = |name: &str| files.iter().any(|(held, _)| *held == name);
    ReadFiles::of_the_user(&language(), is_there, content_of).unwrap()
}

fn layers_with(files: &[(&str, Content)]) -> Layers {
    let shipped = shipped_by_hanji();
    let layers = layers_of(Some(read(files)), (&language(), &shipped), &mut Vec::new());
    layers.unwrap()
}

fn the_line_left_out(layers: &Layers) -> LeftOut {
    let left_out: Vec<LeftOut> = layers.lines.left_out().cloned().collect();
    let [left_out] = left_out.as_slice() else {
        panic!("{left_out:?}");
    };
    left_out.clone()
}

fn assert_the_key_is_in_force(layers: &Layers) {
    let key = Combination::written("cmd+k").unwrap();
    assert_eq!(layers.order_of(key), Some(&order("new-tab")));
}

#[test]
fn a_file_of_lines_that_cannot_be_taken_is_one_fault_beside_the_scheme_files() {
    let [too_large, of_too_many_bytes] = larger_than_a_file_may_be();
    for (lines, kind, told) in [
        (too_large, Kind::Read, "1 MiB"),
        (of_too_many_bytes, Kind::Read, "1 MiB"),
        (no_utf_8(), Kind::Read, "UTF-8"),
        (not_readable(), Kind::File, "permission denied"),
    ] {
        let layers = layers_with(&[("init.scm", text(A_KEY)), ("hanjirc", lines)]);

        let failure = the_line_left_out(&layers).failure;
        assert_eq!(
            (failure.kind, failure.place.file.as_str()),
            (kind, "hanjirc")
        );
        assert!(failure.message.contains("hanjirc"), "{failure}");
        assert!(failure.message.contains(told), "{failure}");
        assert_eq!(layers.lines.applied().count(), 0);
        assert_the_key_is_in_force(&layers);
    }
}

#[test]
fn a_look_that_cannot_be_taken_is_one_fault_and_the_file_is_applied() {
    let [too_large, of_too_many_bytes] = larger_than_a_file_may_be();
    for (look, told) in [
        (too_large, "1 MiB"),
        (of_too_many_bytes, "1 MiB"),
        (no_utf_8(), "UTF-8"),
    ] {
        let lines = text("look paper\nset font-size 15");

        let layers = layers_with(&[("hanjirc", lines), ("looks/paper", look)]);

        let failure = the_line_left_out(&layers).failure;
        assert_eq!(
            (failure.kind, failure.place.file.as_str()),
            (Kind::Read, "looks/paper")
        );
        assert!(failure.message.contains(told), "{failure}");
        assert_eq!(layers.options.font_size, Some(15.0));
    }
}

#[test]
fn a_byte_that_is_no_text_is_told_with_its_place() {
    let layers = layers_with(&[("hanjirc", no_utf_8())]);

    let failure = the_line_left_out(&layers).failure;
    assert_eq!(failure.place.to_string(), "hanjirc:2:5");
}

#[test]
fn the_file_of_lines_counts_for_the_limit_of_files() {
    let names: Vec<String> = (1..64).map(|number| format!("part-{number}.scm")).collect();
    let loads = names.iter().map(|name| format!("(load \"{name}\")"));
    let init = [A_KEY.to_owned()]
        .into_iter()
        .chain(loads)
        .collect::<Vec<_>>()
        .join("\n");
    let mut files = vec![("init.scm", text(&init)), ("hanjirc", text(A_SIZE))];
    files.extend(names.iter().map(|name| (name.as_str(), text(""))));

    let layers = layers_with(&files);

    let failure = the_line_left_out(&layers).failure;
    assert_eq!(
        (failure.kind, failure.place.file.as_str()),
        (Kind::Read, "hanjirc")
    );
    assert!(failure.message.contains("64 files"), "{failure}");
    assert_the_key_is_in_force(&layers);
    assert_eq!(layers.options.font_size, Some(14.0));
}

#[test]
fn a_look_is_the_file_too_many_when_the_file_of_lines_is_the_last_that_fits() {
    let names: Vec<String> = (1..63).map(|number| format!("part-{number}.scm")).collect();
    let loads = names.iter().map(|name| format!("(load \"{name}\")"));
    let init = loads.collect::<Vec<_>>().join("\n");
    let mut files = vec![
        ("init.scm", text(&init)),
        ("hanjirc", text("look paper\nset font-size 15")),
        ("looks/paper", text("set size-row 54")),
    ];
    files.extend(names.iter().map(|name| (name.as_str(), text(""))));

    let layers = layers_with(&files);

    let failure = the_line_left_out(&layers).failure;
    assert_eq!(failure.place.file, "looks/paper");
    assert_eq!(layers.options.font_size, Some(15.0));
}

#[test]
fn the_file_of_lines_counts_for_the_limit_of_bytes_together() {
    let init = format!("{A_KEY} (load \"a\") (load \"b\") (load \"c\") (load \"d\")");
    let full = || text(&"\n".repeat(MEBIBYTE));
    let rest = text(&"\n".repeat(MEBIBYTE - init.len()));

    let layers = layers_with(&[
        ("init.scm", text(&init)),
        ("a", full()),
        ("b", full()),
        ("c", full()),
        ("d", rest),
        ("hanjirc", text(A_SIZE)),
    ]);

    let failure = the_line_left_out(&layers).failure;
    assert_eq!(
        (failure.kind, failure.place.file.as_str()),
        (Kind::Read, "hanjirc")
    );
    assert!(failure.message.contains("4 MiB"), "{failure}");
    assert_the_key_is_in_force(&layers);
}

#[test]
fn a_look_that_is_not_there_costs_its_line_and_is_still_a_file_to_watch() {
    let lines = text("look paper\nset font-size 15");
    let missing = vec![("hanjirc", lines.clone())];
    let refused = vec![("hanjirc", lines), ("looks/paper", not_readable())];
    for files in [missing, refused] {
        assert_eq!(read(&files).asked, ["hanjirc", "looks/paper"]);

        let layers = layers_with(&files);

        let failure = the_line_left_out(&layers).failure;
        assert_eq!(
            (failure.place.to_string(), failure.kind),
            at("hanjirc:1:6", Kind::File)
        );
        assert!(failure.message.contains("looks/paper"), "{failure}");
        assert_eq!(layers.options.font_size, Some(15.0));
    }
}

#[test]
fn a_name_of_another_form_reads_no_file() {
    for (line, kind) in [
        ("look ../other", Kind::Value),
        ("look themes/paper", Kind::Value),
        ("look Paper", Kind::Value),
        ("look \"paper\"", Kind::Type),
    ] {
        let asked = RefCell::new(Vec::new());
        let read = ReadFiles::of_the_user(
            &language(),
            |name| name == "hanjirc",
            |name| {
                asked.borrow_mut().push(name.to_owned());
                text(if name == "hanjirc" { line } else { "" })
            },
        );

        let shipped = shipped_by_hanji();
        let layers = layers_of(read, (&language(), &shipped), &mut Vec::new()).unwrap();

        assert_eq!(asked.into_inner(), ["hanjirc"], "{line}");
        let failure = the_line_left_out(&layers).failure;
        assert_eq!(
            (failure.place.to_string(), failure.kind),
            at("hanjirc:1:6", kind)
        );
    }
}

#[test]
fn a_look_is_read_by_a_name_with_a_digit_and_a_hyphen_and_the_second_is_not() {
    let files = [
        ("hanjirc", text("look paper-2\n\n\nlook night")),
        ("looks/paper-2", text("set size-row 54")),
        ("looks/night", text("set size-row 60")),
    ];

    let read = read(&files);

    assert_eq!(read.asked, ["hanjirc", "looks/paper-2"]);
    let layers = layers_with(&files);
    let failure = the_line_left_out(&layers).failure;
    assert_eq!(
        (failure.place.to_string(), failure.kind),
        at("hanjirc:4:6", Kind::Duplicate)
    );
    let first = failure.first_set_at.map(|place| place.to_string());
    assert_eq!(first.as_deref(), Some("hanjirc:1:6"));
}

#[test]
fn a_look_that_no_line_names_is_not_read() {
    let files = [
        ("hanjirc", text(A_SIZE)),
        ("looks/night", text("sett size-row 54")),
    ];

    assert_eq!(read(&files).asked, ["hanjirc"]);
    assert_eq!(layers_with(&files).lines.left_out().count(), 0);
}

#[test]
fn the_file_of_lines_is_read_after_the_scheme_files() {
    let files = [
        ("hanjirc", text("look paper")),
        ("looks/paper", text("set size-row 54")),
        ("settings.scm", text("")),
        ("init.scm", text("(load \"keys.scm\")")),
        ("keys.scm", text(A_KEY)),
    ];

    let read = read(&files);

    let names = [
        "init.scm",
        "keys.scm",
        "settings.scm",
        "hanjirc",
        "looks/paper",
    ];
    assert_eq!(read.asked, names);
    let held: Vec<&str> = read.held.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(held, names);
}

#[test]
fn a_folder_without_the_three_files_leaves_the_default_configuration_in_force() {
    let mut world = World::of_hanji(&[("init.scm", A_KEY), ("old.scm", "(")]);

    world.save_the_files(&[("old.scm", "("), ("looks/night", "sett")]);

    let key = Combination::written("cmd+k").unwrap();
    assert_eq!(world.runtime.layers().order_of(key), None);
    assert_eq!(world.notices(), Vec::<String>::new());
    assert!(world.runtime.layers().user.is_none());
}
