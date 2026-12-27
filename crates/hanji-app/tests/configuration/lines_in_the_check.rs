#![cfg(test)]

use std::fs;

use hanji_app::configuration::log::ConfigurationLog;
use hanji_configuration::output::Output;

use crate::tools::{Checked, check, json, printed};
use crate::world::Home;

fn home_with(name: &str, files: &[(&str, &str)]) -> Home {
    let home = Home::named(name);
    for (file, text) in files {
        home.write(file, text);
    }
    home
}

fn checked(name: &str, files: &[(&str, &str)]) -> (Output, String) {
    let output = check(&home_with(name, files), &[]);
    let text = printed(&output);
    (output, text)
}

fn places_in(text: &str) -> Vec<String> {
    let of_the_faults = text.lines().filter(|line| !line.starts_with(' '));
    of_the_faults
        .map(|line| line.split(": ").take(2).collect::<Vec<_>>().join(": "))
        .collect()
}

#[test]
fn each_line_that_would_be_left_out_is_printed_with_its_source() {
    let lines = "set font-size 15\nset font-sise 16\n\n\nset cursor-shape box";

    let (output, text) = checked(
        "check-lines",
        &[("init.scm", "(define a 1)"), ("hanjirc", lines)],
    );

    assert_eq!(
        places_in(&text),
        ["hanjirc:2:5: unknown-name", "hanjirc:5:18: value"]
    );
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows[1], "  set font-sise 16");
    assert!(
        rows[2].starts_with("  expected the name of a setting"),
        "{text}"
    );
    assert_eq!(rows[3], "  found `font-sise`");
    assert_eq!(output.status, 1);
}

#[test]
fn a_fault_in_a_look_is_printed_with_the_look_as_its_file() {
    let (output, text) = checked(
        "check-look",
        &[
            ("hanjirc", "look paper"),
            ("looks/paper", "# paper\n\nset font-size 15"),
        ],
    );

    assert_eq!(places_in(&text), ["looks/paper:3:5: not-allowed-here"]);
    assert_eq!(output.status, 1);
}

#[test]
fn a_file_of_lines_that_works_is_listed_with_its_look() {
    for (name, files, listed) in [
        (
            "check-lines-alone",
            vec![("hanjirc", "set font-size 15")],
            "hanjirc\n",
        ),
        (
            "check-lines-and-look",
            vec![
                ("init.scm", ""),
                ("hanjirc", "look paper"),
                ("looks/paper", "set terminal-cursor #ff8800"),
            ],
            "init.scm\nhanjirc\nlooks/paper\n",
        ),
    ] {
        let (output, text) = checked(name, &files);

        assert_eq!((text.as_str(), output.status), (listed, 0));
    }
}

#[test]
fn a_look_that_no_line_names_is_not_checked() {
    let (output, text) = checked(
        "check-another-look",
        &[("hanjirc", "set font-size 15"), ("looks/night", "sett")],
    );

    assert_eq!((text.as_str(), output.status), ("hanjirc\n", 0));
}

#[test]
fn at_most_100_lines_are_printed_and_then_the_count_of_the_others() {
    let (output, text) = checked("check-150-lines", &[("hanjirc", &"sett\n".repeat(150))]);

    let rows: Vec<&str> = text.lines().filter(|row| !row.starts_with(' ')).collect();
    assert_eq!(rows.len(), 101);
    assert!(rows[99].starts_with("hanjirc:100:1: "), "{}", rows[99]);
    assert_eq!(rows[100], "lines left out that are not listed here: 50");
    assert_eq!(output.status, 1);
}

#[test]
fn beside_scheme_files_that_do_not_work_a_line_that_may_rest_on_them_is_not_printed() {
    for (number, init) in [
        "(define a 1",
        "(set-options! :font-size 14) (frobnicate)",
        "(set-options! :font-size 14) (car '())",
    ]
    .into_iter()
    .enumerate()
    {
        let (output, text) = checked(
            &format!("check-both-{number}"),
            &[
                ("init.scm", init),
                (
                    "hanjirc",
                    "set font-size 15\nset font-sise 15\nbind cmd+r review",
                ),
            ],
        );

        let places = places_in(&text);
        let [of_the_scheme_file, of_the_line] = &places[..] else {
            panic!("{init}: {text}");
        };
        assert!(of_the_scheme_file.starts_with("init.scm:1:"), "{text}");
        assert_eq!(of_the_line, "hanjirc:2:5: unknown-name");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_part_that_fails_is_printed_beside_the_line_that_is_left_out() {
    let (output, text) = checked(
        "check-part-and-line",
        &[
            (
                "init.scm",
                "(define-part :agent-list (lambda (view) (car '())))",
            ),
            ("hanjirc", "bind cmd+r review"),
        ],
    );

    let places = places_in(&text);
    assert!(places[0].starts_with("init.scm:1:"), "{text}");
    assert_eq!(places[1..], ["hanjirc:1:12: value"]);
    assert_eq!(output.status, 1);
}

#[test]
fn a_faulty_line_is_not_written_to_the_log() {
    let home = home_with("check-lines-log", &[("hanjirc", "sett")]);
    let log = ConfigurationLog::in_the_home(&home.path).path;
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    fs::write(&log, "a line of the app\n").unwrap();

    let output = check(&home, &[]);

    assert!(printed(&output).starts_with("hanjirc:1:1: unknown-name: "));
    assert_eq!(output.errors, "");
    assert_eq!(fs::read_to_string(log).unwrap(), "a line of the app\n");
}

#[test]
fn the_three_files_are_named_when_the_folder_holds_none_of_them() {
    let home = home_with("check-none-of-three", &[("looks/paper", "sett")]);

    let output = check(&home, &[]);

    let text = printed(&output);
    assert!(
        text.ends_with(
            "holds no init.scm, no settings.scm and no hanjirc, so the default configuration is \
             used\n"
        ),
        "{text}"
    );
    assert_eq!(output.status, 0);
}

#[test]
fn a_program_gets_the_line_that_would_be_left_out() {
    let home = home_with(
        "json-line",
        &[("hanjirc", "set cursor-shape bar\nset font-sise 15")],
    );

    let output = check(&home, &["--json"]);

    let Checked {
        works,
        files,
        errors,
        ..
    } = json(&output);
    assert!(!works);
    assert_eq!(files, ["hanjirc"]);
    let [error] = &errors[..] else {
        panic!("{} errors", errors.len());
    };
    assert_eq!(
        (error.kind.as_str(), error.file.as_str()),
        ("unknown-name", "hanjirc")
    );
    assert_eq!((error.line, error.column), (2, 5));
    assert_eq!((error.end_line, error.end_column), (2, 14));
    assert_eq!(output.status, 1);
}

#[test]
fn a_program_gets_every_line_that_would_be_left_out() {
    let home = home_with("json-150-lines", &[("hanjirc", &"sett\n".repeat(150))]);

    let checked: Checked = json(&check(&home, &["--json"]));

    assert_eq!(checked.errors.len(), 150);
}
