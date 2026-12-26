#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{self, Command};

use hanji_app::configuration::tools::Tool;
use hanji_configuration::awkward_views::awkward_views;
use hanji_configuration::definitions::Binding;
use hanji_configuration::offers;
use hanji_configuration::output::Output;
use hanji_configuration::sentences::Failed;
use hanji_configuration::shipped::Shipped;
use hanji_lisp::{Group, Language, Offer, Parameter, Shape, Takes};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::world::{
    DEFAULT, Home, TREES_WITH_A_MISPLACED_DRAWER, World, command_with, evaluations_with_a_yes,
    language, part_with, shipped_with, window_with, works,
};

#[derive(Deserialize)]
pub struct Checked {
    version: u32,
    pub works: bool,
    pub files: Vec<String>,
    pub errors: Vec<CheckedError>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckedError {
    pub kind: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
    message: String,
    expected: String,
    found: String,
    calls: Vec<CheckedCall>,
}

#[derive(Deserialize)]
pub struct CheckedCall {
    name: String,
    line: u32,
}

#[derive(Deserialize)]
struct Listed {
    names: Vec<ListedName>,
}

#[derive(Deserialize, PartialEq, Debug)]
struct ListedName {
    name: String,
    arguments: String,
    gives: String,
    allowed: Vec<String>,
    sentence: String,
    example: String,
}

fn run_with(tool: Tool, (home, arguments): (&Home, &[&str]), input: &str) -> Output {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    let shipped = shipped_with(DEFAULT);
    tool.run(
        (&arguments, &mut input.as_bytes()),
        (&home.path, &language(), &shipped),
    )
}

pub fn check(home: &Home, arguments: &[&str]) -> Output {
    run_with(Tool::Check, (home, arguments), "")
}

fn format(home: &Home, arguments: &[&str]) -> Output {
    run_with(Tool::Format, (home, arguments), "")
}

fn names(arguments: &[&str]) -> Output {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    Tool::Names.run(
        (&arguments, &mut "".as_bytes()),
        (Path::new("/no-home"), &language(), &Shipped::default()),
    )
}

fn words_of_the_evaluations(allowed: Group) -> Vec<String> {
    evaluations_with_a_yes(allowed)
        .into_iter()
        .zip(["loading", "a part", "a command"])
        .filter(|(is_allowed, _)| *is_allowed)
        .map(|(_, word)| word.to_owned())
        .collect()
}

pub fn printed(output: &Output) -> String {
    String::from_utf8(output.out.clone()).unwrap()
}

pub fn json<Read: DeserializeOwned>(output: &Output) -> Read {
    serde_json::from_slice(&output.out).unwrap()
}

pub fn checked(name: &str, init: &str) -> (Output, String) {
    let home = Home::named(name);
    home.write("init.scm", init);
    let output = check(&home, &[]);
    let text = printed(&output);
    (output, text)
}

#[test]
fn each_word_of_the_program_has_its_tool() {
    for (word, tool) in [
        ("check", Some(Tool::Check)),
        ("draw", Some(Tool::Draw)),
        ("names", Some(Tool::Names)),
        ("lines", Some(Tool::Lines)),
        ("format", Some(Tool::Format)),
        ("write-default", Some(Tool::WriteDefault)),
        ("(close-tab 1)", None),
    ] {
        assert_eq!(Tool::of(word), tool, "{word}");
    }
}

#[test]
fn a_configuration_that_works_is_listed_by_its_files() {
    let home = Home::named("check-works");
    home.write("init.scm", "(load \"keys.scm\")");
    home.write("keys.scm", "(bind-key \"cmd+r\" 'new-tab)");

    let output = check(&home, &[]);

    assert_eq!(printed(&output), "init.scm\nkeys.scm\n");
    assert_eq!(output.status, 0);
}

#[test]
fn a_font_that_the_computer_lacks_passes_the_check() {
    let (output, text) = checked(
        "check-font",
        "(set-options! :font-families '(\"No Such Font\"))",
    );

    assert_eq!((text.as_str(), output.status), ("init.scm\n", 0));
}

#[test]
fn an_error_is_printed_with_its_line() {
    let (output, text) = checked("check-error", "\n(set-options! :font-size 5)");

    assert!(text.starts_with("init.scm:2:26: value:"), "{text}");
    for part in [
        "(set-options! :font-size 5)",
        "6 to 72",
        "found the integer 5",
    ] {
        assert!(text.contains(part), "{text}");
    }
    assert_eq!(output.status, 1);
}

#[test]
fn a_form_that_is_not_well_made_is_found_in_a_function_that_nothing_calls() {
    for (place, (function, beginning)) in [
        ("(define (f) (if))", "init.scm:1:13: arguments:"),
        ("(define (f) (let ((x)) x))", "init.scm:1:19: type:"),
        ("(define (f) (lambda (x x) x))", "init.scm:1:24: duplicate:"),
    ]
    .into_iter()
    .enumerate()
    {
        let (output, text) = checked(&format!("check-form-{place}"), function);

        assert!(text.starts_with(beginning), "{function}: {text}");
        assert_eq!(output.status, 1, "{function}");
    }
}

#[test]
fn a_folder_that_does_not_exist_is_a_wrong_call() {
    let home = Home::named("check-missing");
    let missing = home.path.join("missing").display().to_string();

    for arguments in [vec![missing.as_str()], vec!["--json", missing.as_str()]] {
        let output = check(&home, &arguments);

        assert_eq!((printed(&output).as_str(), output.status), ("", 2));
        assert!(
            output.errors.contains("does not exist"),
            "{}",
            output.errors
        );
    }
}

#[test]
fn a_word_that_the_check_does_not_know_is_a_wrong_call() {
    let home = Home::named("check-word");
    home.write("init.scm", "(car '())");
    let folder = home.configuration().display().to_string();

    for (arguments, unknown) in [
        (vec!["--fast"], "`--fast`"),
        (vec![folder.as_str(), "other"], "`other`"),
    ] {
        let output = check(&home, &arguments);

        assert_eq!((printed(&output).as_str(), output.status), ("", 2));
        assert!(output.errors.contains(unknown), "{}", output.errors);
    }
}

#[test]
fn the_folder_that_is_given_is_checked() {
    let home = Home::named("check-given");
    home.write("init.scm", "(car '())");
    let other = home.path.join("other");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("init.scm"), "(define a 1)").unwrap();

    let output = check(&home, &[&other.display().to_string()]);

    assert_eq!(
        (printed(&output).as_str(), output.status),
        ("init.scm\n", 0)
    );
}

#[test]
fn the_check_gives_the_error_of_the_app() {
    let without_end = "(let on () (on))";
    for (name, init) in [
        ("check-loading", without_end.to_owned()),
        ("check-building", part_with(without_end)),
        ("check-open-tab", "(open-tab)".to_owned()),
    ] {
        let mut world = World::with("");
        world.save(&init);
        let of_the_app = world.failure();
        let beginning = of_the_app
            .split(": ")
            .take(2)
            .collect::<Vec<_>>()
            .join(": ");

        let (output, text) = checked(name, &init);

        assert!(text.starts_with(&beginning), "{of_the_app}\n{text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn the_check_calls_no_command() {
    let (output, _) = checked(
        "check-commands",
        "(define-command 'go (lambda () (begin (log-message \"called\") (car '()))))",
    );

    assert_eq!((output.status, output.errors.as_str()), (0, ""));
}

#[test]
fn a_message_for_the_log_goes_to_the_errors_of_the_check() {
    let home = Home::named("check-message");
    home.write("init.scm", "(log-message \"loaded\")");

    let output = check(&home, &[]);

    assert!(output.errors.contains("loaded"), "{}", output.errors);
    assert!(!home.path.join("Library").exists());
}

#[test]
fn without_a_configuration_the_check_names_the_default_one() {
    let home = Home::named("check-none");
    for makes_the_folder in [false, true] {
        if makes_the_folder {
            fs::create_dir_all(home.configuration()).unwrap();
        }

        let output = check(&home, &[]);

        assert!(printed(&output).contains("the default configuration is used"));
        assert_eq!(output.status, 0);
    }
}

#[test]
fn the_file_of_the_settings_alone_is_checked() {
    let home = Home::named("check-settings");
    home.write("settings.scm", "(set-options! :font-size 16)");

    let output = check(&home, &[]);

    assert_eq!(printed(&output), "settings.scm\n");
    assert_eq!(output.status, 0);
}

#[test]
fn an_option_that_two_files_set_is_found_with_both_places() {
    let home = Home::named("check-twice");
    home.write("init.scm", "(set-options! :font-size 15)");
    home.write("settings.scm", "(set-options! :font-size 16)");

    let output = check(&home, &[]);

    let text = printed(&output);
    for part in [": duplicate: ", "init.scm:1:", "settings.scm:1:"] {
        assert!(text.contains(part), "{text}");
    }
    assert_eq!(output.status, 1);
}

#[test]
fn a_given_folder_without_a_configuration_is_checked_as_the_default_one() {
    let home = Home::named("check-empty");
    home.write("init.scm", "(car '())");
    let empty = home.path.join("other");
    fs::create_dir_all(&empty).unwrap();

    let output = check(&home, &[&empty.display().to_string()]);

    assert!(printed(&output).contains("the default configuration is used"));
    assert_eq!(output.status, 0);
}

#[test]
fn a_drawer_in_another_place_than_under_the_agent_terminal_is_found() {
    for (place, node) in TREES_WITH_A_MISPLACED_DRAWER.into_iter().enumerate() {
        let (output, text) = checked(&format!("check-drawer-{place}"), &window_with(node));

        assert!(text.starts_with("init.scm:1:"), "{node}: {text}");
        assert!(text.contains(": not-allowed-here: `(drawer)`"), "{text}");
        assert_eq!(output.status, 1, "{node}");
    }
}

#[test]
fn a_part_that_fails_without_a_tab_is_found() {
    let part = part_with("\n(text (get (car (get view :tabs)) :name))");

    let (output, text) = checked("check-no-tab", &part);

    assert!(text.starts_with("init.scm:2:"), "{text}");
    assert!(text.contains("the view that has no tab"), "{text}");
    assert_eq!(output.status, 1);
}

fn is_found_with(condition: &str, view: &str) {
    let part = part_with(&format!("(if {condition} (car '()) (row))"));
    let name = condition.replace(|sign: char| !sign.is_alphanumeric(), "");
    let home = Home::named(&format!("check-{name}"));
    home.write("init.scm", &part);

    let output = check(&home, &[]);

    let text = printed(&output);
    assert!(text.contains(view), "{condition}: {text}");
    assert_eq!(output.status, 1);
}

pub fn conditions_of_the_other_views() -> [(String, &'static str); 8] {
    let count = "(length (get view :tabs))";
    let first = "(get (car (get view :tabs)) ";
    let has_a_tab = format!("(> {count} 0)");
    [
        (format!("(= {count} 1)"), "with one tab"),
        (format!("(= {count} 64)"), "with 64 tabs"),
        (
            format!("(and {has_a_tab} (> (string-length {first}:name)) 100))"),
            "with a name of 1 KiB",
        ),
        (
            format!("(and {has_a_tab} {first}:drawer))"),
            "with an open drawer",
        ),
        (
            "(eq? (get view :focus) ':drawer)".to_owned(),
            "with an open drawer",
        ),
        (
            "(eq? (get view :appearance) ':dark)".to_owned(),
            "in the dark appearance",
        ),
        (
            "(< (get (get view :window) :width) 500)".to_owned(),
            "480 by 320",
        ),
        (
            "(eq? (get view :connection) ':lost)".to_owned(),
            "with a lost connection",
        ),
    ]
}

#[test]
fn a_part_that_fails_with_one_of_the_other_views_is_found() {
    for (condition, view) in conditions_of_the_other_views() {
        is_found_with(&condition, view);
    }
}

#[test]
fn a_part_that_fails_with_one_state_is_found() {
    for (name, word) in [
        (":condition", ":running"),
        (":condition", ":ended"),
        (":condition", ":off"),
        (":status", ":idle"),
        (":status", ":working"),
        (":status", ":done"),
        (":status", ":blocked"),
        (":status", ":error"),
        (":kind", ":permission"),
        (":kind", ":question"),
        (":kind", ":auth"),
    ] {
        let condition = format!(
            "(and (> (length (get view :tabs)) 1)
                  (any (lambda (tab) (eq? (get tab {name}) '{word})) (get view :tabs)))"
        );
        is_found_with(&condition, "with 64 tabs");
    }
}

#[test]
fn a_part_that_fails_on_a_message_or_on_what_was_seen_is_found() {
    for (fails, view) in [
        ("(get tab :message)", "with 64 tabs"),
        ("(not (get tab :message))", "with one tab"),
        ("(get tab :seen)", "with 64 tabs"),
        ("(not (get tab :seen))", "with one tab"),
    ] {
        let condition = format!("(any (lambda (tab) {fails}) (get view :tabs))");
        is_found_with(&condition, view);
    }
}

#[test]
fn a_part_that_fails_on_a_place_text_is_found() {
    for (fails, view) in [
        ("(not (string=? place \"\"))", "with 64 tabs"),
        ("(= (string-length place) 80)", "with 64 tabs"),
        ("(string=? place \"\")", "with one tab"),
    ] {
        let condition = format!(
            "(any (lambda (tab) (let ((place (get tab :place))) {fails})) (get view :tabs))"
        );
        is_found_with(&condition, view);
    }
}

#[test]
fn a_part_that_fails_with_one_kind_of_letter_is_found() {
    for fails in [
        "(string-contains name \"긴\")",
        "(string-contains name \"🦀\")",
        "(string<? \"ㄱ\" name)",
    ] {
        let condition =
            format!("(any (lambda (tab) (let ((name (get tab :name))) {fails})) (get view :tabs))");
        is_found_with(&condition, "with a name of 1 KiB");
    }
    let [_, _, _, with_a_long_name, ..] = awkward_views();
    assert!(with_a_long_name.view.tabs[0].tab.name.len() > 1_000);
}

#[test]
fn of_each_part_the_first_view_that_fails_is_told() {
    let init = "(define-part :tab-bar
                  (lambda (view) (if (null? (get view :tabs)) (row) (car '()))))
                (define-part :agent-list (lambda (view) (car '())))";

    let (output, text) = checked("check-first-views", init);

    let mut errors: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("init.scm"))
        .collect();
    errors.sort_unstable();
    let [of_the_bar, of_the_list] = errors[..] else {
        panic!("{text}");
    };
    assert!(of_the_bar.starts_with("init.scm:2:"), "{text}");
    assert!(of_the_bar.ends_with("the view with one tab"), "{text}");
    assert!(of_the_list.starts_with("init.scm:3:"), "{text}");
    assert!(of_the_list.ends_with("the view that has no tab"), "{text}");
    assert_eq!(output.status, 1);
}

#[test]
fn each_unknown_name_of_a_file_is_found() {
    let (output, text) = checked(
        "check-two",
        "(define (one) (first-unknown))\n(define (two) (second-unknown))\n(/ 1 0)",
    );

    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("init.scm"))
        .collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(lines[0].contains("first-unknown") && lines[1].contains("second-unknown"));
    assert_eq!(output.status, 1);
}

#[test]
fn the_errors_of_two_files_are_in_their_order() {
    let home = Home::named("check-order");
    home.write(
        "init.scm",
        "(load \"keys.scm\")\n\n\n\n[x 1]\n\n\n\n(frobnicate)",
    );
    home.write("keys.scm", "\n(frobnicate)");

    let text = printed(&check(&home, &[]));

    let places: Vec<String> = text
        .lines()
        .filter(|line| line.contains(".scm:"))
        .map(|line| line.split(':').take(2).collect::<Vec<_>>().join(":"))
        .collect();
    assert_eq!(places, ["init.scm:5", "init.scm:9", "keys.scm:2"]);
}

#[test]
fn at_most_100_errors_are_printed() {
    let (_, text) = checked("check-150", &"(frobnicate)\n".repeat(150));

    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("init.scm"))
        .collect();
    assert_eq!(lines.len(), 100);
    assert!(lines[99].starts_with("init.scm:100:"), "{}", lines[99]);
}

#[test]
fn an_error_in_json_surrounds_the_name() {
    let home = Home::named("json-error");
    home.write("init.scm", "\n(frobnicate 1)");

    let output = check(&home, &["--json"]);

    let Checked { works, errors, .. } = json(&output);
    assert!(!works);
    let [error] = &errors[..] else {
        panic!("{} errors", errors.len());
    };
    assert_eq!((error.line, error.column), (2, 2));
    assert_eq!((error.end_line, error.end_column), (2, 12));
    assert_eq!(output.status, 1);
}

#[test]
fn a_configuration_that_works_is_told_in_json() {
    let home = Home::named("json-works");
    home.write("init.scm", "(define a 1)");

    let output = check(&home, &["--json"]);

    let Checked {
        works,
        files,
        errors,
        ..
    } = json(&output);
    assert!(works && errors.is_empty());
    assert_eq!(files, ["init.scm"]);
    assert_eq!(output.status, 0);
}

#[test]
fn without_a_configuration_the_json_works_and_the_errors_name_the_default_one() {
    let home = Home::named("json-none");

    let output = check(&home, &["--json"]);

    let Checked {
        works,
        files,
        errors,
        ..
    } = json(&output);
    assert!(works && files.is_empty() && errors.is_empty());
    assert!(
        output.errors.contains("the default configuration is used"),
        "{}",
        output.errors
    );
    assert_eq!(output.status, 0);
}

#[test]
fn an_error_in_json_holds_what_the_app_knows_of_it() {
    let home = Home::named("json-calls");
    let init = format!(
        "(define (row-of name) (text (number->string (+ 1 name))))\n{}",
        part_with("(column (row-of \"claude\"))")
    );
    home.write("init.scm", &init);

    let checked: Checked = json(&check(&home, &["--json"]));

    assert_eq!(checked.version, 1);
    let error = &checked.errors[0];
    assert_eq!(
        (error.kind.as_str(), error.file.as_str()),
        ("type", "init.scm")
    );
    assert_ne!(error.message, "");
    assert!(error.expected.contains("a number"), "{}", error.expected);
    assert!(error.found.contains("claude"), "{}", error.found);
    let mut calls = error.calls.iter();
    assert!(calls.any(|call| call.name == "row-of" && call.line > 0));
}

#[test]
fn one_name_is_looked_up() {
    let output = names(&["open-tab"]);

    let text = printed(&output);
    for part in [
        ":folder",
        ":command",
        ":resume-command",
        "\n  gives: the `:id` of the tab or a refusal\n",
        "\n  allowed in: a command\n",
        "\n  example: (open-tab",
    ] {
        assert!(text.contains(part), "{text}");
    }
    assert_eq!(output.status, 0);
}

#[test]
fn every_name_is_printed_with_all_that_is_known() {
    let text = printed(&names(&[]));

    for name in ["guard", "map", "open-tab"] {
        assert!(text.lines().any(|line| line == name), "{name}");
    }
    let expected: Vec<String> = language()
        .names()
        .iter()
        .map(|known| {
            for told in [&known.gives, &known.sentence, &known.example] {
                assert!(!told.is_empty(), "{}", known.name);
            }
            format!(
                "{}\n  arguments: {}\n  gives: {}\n  allowed in: {}\n  {}\n  example: {}\n\n",
                known.name,
                known.arguments,
                known.gives,
                words_of_the_evaluations(known.allowed).join(", "),
                known.sentence,
                known.example
            )
        })
        .collect();
    assert_eq!(text, expected.concat());
}

#[test]
fn a_function_that_the_language_gets_is_listed() {
    let mut offers = offers::all();
    offers.push(Offer {
        name: "fold-a-crane".to_owned(),
        allowed: Group::Running,
        shape: Shape {
            needed: vec![Parameter::new("paper", Takes::Symbol)],
            ..Shape::default()
        },
        gives: "a crane".to_owned(),
        sentence: "Folds a crane out of one paper.".to_owned(),
        example: "(fold-a-crane 'hanji)".to_owned(),
    });
    let with_one_more =
        Language::with(offers, vec!["a node".to_owned(), "a percentage".to_owned()]).unwrap();

    let output = Tool::Names.run(
        (&[], &mut "".as_bytes()),
        (Path::new("/no-home"), &with_one_more, &Shipped::default()),
    );

    let added = "fold-a-crane\n  arguments: paper\n  gives: a crane\n  allowed in: a command\n  \
                 Folds a crane out of one paper.\n  example: (fold-a-crane 'hanji)\n\n";
    assert_eq!(printed(&output), format!("{}{added}", printed(&names(&[]))));
}

#[test]
fn an_unknown_name_is_answered_as_the_loading_does() {
    for (unknown, nearest) in [("opne-tab", "open-tab"), ("defun", "define")] {
        let output = names(&[unknown]);

        assert!(output.errors.contains("does not have"), "{}", output.errors);
        assert!(output.errors.contains(nearest), "{}", output.errors);
        assert_eq!(output.status, 2);
    }
}

#[test]
fn the_names_are_given_to_a_program() {
    let Listed { names: listed } = json(&names(&["--json"]));

    let known = language();
    assert_eq!(listed.len(), known.names().len());
    for (listed, known) in listed.iter().zip(known.names()) {
        assert_eq!(listed.allowed, words_of_the_evaluations(known.allowed));
        let texts = [&listed.name, &listed.arguments, &listed.gives];
        assert_eq!(texts, [&known.name, &known.arguments, &known.gives]);
        let texts = [&listed.sentence, &listed.example];
        assert_eq!(texts, [&known.sentence, &known.example]);
    }
}

const COMMANDS_OF_THE_EXAMPLES: &str = "
(define-command 'close-window (lambda () #t))
(define-command 'open-tab-in (lambda (folder) folder))
(define-command 'use-font-family (lambda (family) family))";

#[test]
fn the_example_of_each_name_of_the_app_works() {
    for offer in offers::all() {
        let example = &offer.example;
        let [loading, building, running] = evaluations_with_a_yes(offer.allowed);
        if loading {
            works(&format!("{COMMANDS_OF_THE_EXAMPLES} {example}"));
        }
        if building {
            works(&format!(
                "(define-part :window
                   (lambda (view) (let ((made {example})) (column (agent-terminal)))))"
            ));
        }
        if running {
            let command = command_with(example);
            let mut world = World::with(&format!("{COMMANDS_OF_THE_EXAMPLES} {command}"));
            world.run("go");
            let failed = Failed::Command.sentence();
            let notices = world.notices();
            assert!(
                notices.iter().all(|notice| !notice.starts_with(failed)),
                "{example}: {notices:?}"
            );
        }
    }
}

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const SIGNAL_AT_THE_LIMIT_OF_A_FILE: i32 = 25;
const UNTIDY: &str = "(define (a)\n1)   \n";
const TIDY: &str = "(define (a)\n  1)\n";

#[test]
fn without_a_path_each_file_of_the_configuration_is_formatted() {
    let home = Home::named("format-all");
    let loads = "(load \"look/list.scm\")\n";
    home.write("init.scm", &format!("{loads}{UNTIDY}"));
    let loaded_from_a_folder = "look/list.scm";
    let that_nothing_loads = "old.scm";
    for file in [loaded_from_a_folder, that_nothing_loads] {
        home.write(file, UNTIDY);
    }

    let output = format(&home, &[]);

    assert_eq!(home.text_of("init.scm"), format!("{loads}{TIDY}"));
    for file in [loaded_from_a_folder, that_nothing_loads] {
        assert_eq!(home.text_of(file), TIDY, "{file}");
    }
    assert_eq!(output, Output::default());
}

fn format_with_files_of_8_kibibytes_at_most(home: &Home, at_the_limit: &str) -> process::Output {
    let script = format!("ulimit -f 8; {at_the_limit}; exec \"$0\" format \"$1\"");
    Command::new("/bin/sh")
        .args(["-c", &script, PROGRAM, &path_in(home, "keys.scm")])
        .env("HOME", &home.path)
        .output()
        .unwrap()
}

fn files_in(home: &Home) -> Vec<String> {
    let entries = fs::read_dir(home.configuration()).unwrap();
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn a_file_that_cannot_be_written_whole_keeps_every_byte_and_is_named() {
    let home = Home::named("format-no-room");
    let untidy = UNTIDY.repeat(4_096);
    home.write("keys.scm", &untidy);

    let output = format_with_files_of_8_kibibytes_at_most(&home, "trap '' XFSZ");

    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(errors.contains("keys.scm: "), "{errors}");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(home.text_of("keys.scm"), untidy);
    assert_eq!(files_in(&home), ["keys.scm"]);
}

#[test]
fn a_file_is_whole_after_the_command_is_ended_while_it_writes() {
    let home = Home::named("format-ended");
    let untidy = UNTIDY.repeat(4_096);
    home.write("keys.scm", &untidy);

    let output = format_with_files_of_8_kibibytes_at_most(&home, "trap - XFSZ");

    assert_eq!(output.status.signal(), Some(SIGNAL_AT_THE_LIMIT_OF_A_FILE));
    assert_eq!(home.text_of("keys.scm"), untidy);
    format(&home, &[]);
    assert_eq!(home.text_of("keys.scm"), TIDY.repeat(4_096));
    assert_eq!(files_in(&home), ["keys.scm"]);
}

#[test]
fn a_formatted_file_keeps_its_permissions() {
    let home = Home::named("format-permissions");
    home.write("keys.scm", UNTIDY);
    let file = path_in(&home, "keys.scm");
    fs::set_permissions(&file, Permissions::from_mode(0o640)).unwrap();

    format(&home, &[]);

    let mode = fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(home.text_of("keys.scm"), TIDY);
    assert_eq!(mode & 0o777, 0o640);
}

#[test]
fn a_file_that_may_only_be_read_is_named_and_left() {
    let home = Home::named("format-read-only");
    home.write("keys.scm", UNTIDY);
    let file = path_in(&home, "keys.scm");
    fs::set_permissions(&file, Permissions::from_mode(0o444)).unwrap();

    let output = format(&home, &[]);

    assert!(output.errors.contains("keys.scm: "), "{}", output.errors);
    assert_eq!(output.status, 1);
    assert_eq!(home.text_of("keys.scm"), UNTIDY);
}

fn path_in(home: &Home, file: &str) -> String {
    home.configuration().join(file).display().to_string()
}

#[test]
fn only_the_file_that_is_given_is_formatted() {
    let home = Home::named("format-one");
    home.write("init.scm", UNTIDY);
    home.write("keys.scm", UNTIDY);

    format(&home, &[&path_in(&home, "keys.scm")]);

    assert_eq!(home.text_of("init.scm"), UNTIDY);
    assert_eq!(home.text_of("keys.scm"), TIDY);
}

#[test]
fn the_file_behind_a_link_is_formatted_and_the_link_stays() {
    let home = Home::named("format-link");
    fs::create_dir_all(home.configuration()).unwrap();
    let file = home.path.join("hanji.scm");
    let link = home.configuration().join("init.scm");
    fs::write(&file, UNTIDY).unwrap();
    symlink(&file, &link).unwrap();

    format(&home, &[]);

    assert_eq!(fs::read_to_string(&file).unwrap(), TIDY);
    assert_eq!(fs::read_link(&link).unwrap(), file);
}

#[test]
fn a_look_at_files_that_are_formatted_ends_with_0() {
    let home = Home::named("format-look-tidy");
    home.write("init.scm", TIDY);

    assert_eq!(format(&home, &["--check"]), Output::default());
}

#[test]
fn a_look_at_a_file_that_is_not_formatted_names_it() {
    let home = Home::named("format-look-untidy");
    home.write("init.scm", UNTIDY);

    let output = format(&home, &["--check"]);

    assert_eq!(
        (printed(&output).as_str(), output.status),
        ("init.scm\n", 1)
    );
    assert_eq!(home.text_of("init.scm"), UNTIDY);
}

#[test]
fn a_text_from_the_input_is_formatted_to_the_output() {
    let home = Home::named("format-input");

    let output = run_with(Tool::Format, (&home, &["-"]), UNTIDY);

    assert_eq!((printed(&output).as_str(), output.status), (TIDY, 0));
    assert!(!home.configuration().exists());
}

const UNREADABLE: &str = "(define (a)\n1   ";

#[test]
fn a_file_that_cannot_be_read_is_left_and_the_others_are_formatted() {
    let home = Home::named("format-unreadable");
    home.write("a.scm", UNREADABLE);
    home.write("b.scm", UNTIDY);

    let output = format(&home, &[]);

    assert_eq!(home.text_of("a.scm"), UNREADABLE);
    assert_eq!(home.text_of("b.scm"), TIDY);
    let text = printed(&output);
    assert!(text.starts_with("a.scm:1:1: read:"), "{text}");
    assert_eq!(output.status, 1);
}

#[test]
fn a_file_that_is_missing_or_closed_is_named_and_the_others_are_formatted() {
    let home = Home::named("format-closed");
    home.write("closed.scm", UNTIDY);
    home.write("keys.scm", UNTIDY);
    let [missing, closed, keys] =
        ["missing.scm", "closed.scm", "keys.scm"].map(|file| path_in(&home, file));
    fs::set_permissions(&closed, Permissions::from_mode(0o000)).unwrap();

    let output = format(&home, &[&missing, &closed, &keys]);

    let named: Vec<bool> = [&missing, &closed, &keys]
        .iter()
        .map(|path| output.errors.contains(path.as_str()))
        .collect();
    assert_eq!(named, [true, true, false], "{}", output.errors);
    assert_eq!(home.text_of("keys.scm"), TIDY);
    assert_eq!(output.status, 1);
}

#[test]
fn an_input_that_cannot_be_read_comes_out_as_it_came() {
    let home = Home::named("format-unreadable-input");

    let output = run_with(Tool::Format, (&home, &["-"]), UNREADABLE);

    assert_eq!((printed(&output).as_str(), output.status), (UNREADABLE, 1));
    assert!(output.errors.contains(": read:"), "{}", output.errors);
}

#[test]
fn the_default_configuration_is_not_written_into_a_folder_with_a_file() {
    let home = Home::named("write-refused");
    home.write("init.scm", "(define a 1)");
    let folder = home.configuration().display().to_string();

    let output = run_with(Tool::WriteDefault, (&home, &[&folder]), "");

    assert!(output.errors.contains("not empty"), "{}", output.errors);
    assert_eq!(output.status, 1);
    assert_eq!(home.text_of("init.scm"), "(define a 1)");
}

#[test]
fn the_default_configuration_that_was_written_works_as_the_one_inside() {
    let home = Home::named("write-default");
    let folder = home.configuration().display().to_string();

    let output = run_with(Tool::WriteDefault, (&home, &[&folder]), "");

    assert_eq!(output.status, 0);
    let written = World::with(&home.text_of("init.scm"));
    let without = World::with("");
    assert_eq!(written.runtime.trees(), without.runtime.trees());
    let [written, without] = [&written, &without].map(|world| world.runtime.layers());
    assert_eq!(written.options, without.options);
    let (user, default) = (written.user.as_ref().unwrap(), &without.default);
    let keys = |bindings: &[Binding]| {
        bindings
            .iter()
            .map(|binding| (binding.key, binding.does.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        keys(&user.definitions.bindings),
        keys(&default.definitions.bindings)
    );
}
