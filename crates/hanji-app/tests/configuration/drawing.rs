#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use hanji_app::configuration::tools::Tool;
use hanji_configuration::output::Output;
use hanji_configuration::shipped::Shipped;

use crate::examples::example_with;
use crate::home_of_a_program::give_the_home;
use crate::read_document::ReadDocument;
use crate::tools::{check, printed};
use crate::world::{DEFAULT, Home, claude, language, shipped_with};

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-app");
const APPEARANCE_AS_A_TEXT: &str = "(text (symbol->string appearance))";
const DARK_WINDOW: &str = "(define-window-example \"창\" (table :appearance :dark))";
const LIGHT_WINDOW: &str = "(define-window-example \"창\" (table :appearance :light))";
const LIGHT_BACKGROUND: &str = "#fefefe";
const DARK_BACKGROUND: &str = "#101010";

pub fn draw_with(shipped: &Shipped, (home, arguments): (&Home, &[&str])) -> Output {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    Tool::Draw.run(
        (&arguments, &mut "".as_bytes()),
        (&home.path, &language(), shipped),
    )
}

pub fn draw(home: &Home, arguments: &[&str]) -> Output {
    draw_with(&shipped_with(DEFAULT), (home, arguments))
}

pub fn drawn((name, init): (&str, &str), arguments: &[&str]) -> String {
    let home = Home::named(name);
    home.write("init.scm", init);
    let output = draw(&home, arguments);
    assert_eq!(output.status, 0, "{}", output.errors);
    printed(&output)
}

pub fn document_of((name, init): (&str, &str), arguments: &[&str]) -> ReadDocument {
    ReadDocument::of(&drawn((name, init), arguments))
}

pub fn shipped_by_hanji() -> Shipped {
    Shipped::with_the_default(claude())
}

fn folder_with(home: &Home, (name, init): (&str, &str)) -> PathBuf {
    let folder = home.path.join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("init.scm"), init).unwrap();
    folder
}

fn assert_nothing_is_drawn(output: &Output, status: u8) {
    assert_eq!((printed(output).as_str(), output.status), ("", status));
}

fn background_of(document: &ReadDocument) -> String {
    document.ruled("body", "background")
}

#[test]
fn an_example_of_a_given_folder_is_drawn() {
    let home = Home::named("draw-given");
    let folder = folder_with(&home, ("other", &example_with("(text \"결제\")")));

    let output = draw(&home, &["줄", &folder.display().to_string()]);

    let document = printed(&output);
    assert!(document.starts_with("<!DOCTYPE html>"), "{document}");
    assert_eq!(document.matches("<!DOCTYPE").count(), 1);
    assert_eq!(ReadDocument::of(&document).texts(), ["결제"]);
    assert_eq!((output.errors.as_str(), output.status), ("", 0));
}

#[test]
fn a_name_is_never_taken_for_a_folder() {
    let home = Home::named("draw-beside-a-folder");
    home.write("init.scm", &example_with("(text \"mine\")"));
    folder_with(&home, ("줄", &example_with("(text \"other\")")));

    let mut command = Command::new(PROGRAM);
    command.args(["draw", "줄"]).current_dir(&home.path);
    give_the_home(&mut command, &home.path);
    let output = command.output().unwrap();

    let document = String::from_utf8(output.stdout).unwrap();
    assert_eq!(ReadDocument::of(&document).texts(), ["mine"]);
    assert!(output.status.success());
}

#[test]
fn a_name_that_no_example_has_is_answered_with_the_nearest_one() {
    let home = Home::named("draw-unknown");
    let row = example_with("(row)");
    let button = row.replace('줄', "단추");
    home.write("init.scm", &format!("{button} {row}"));

    for (unknown, nearest) in [("줄임", "`줄`"), ("아주 다른 단추", "`단추`")] {
        let output = draw(&home, &[unknown]);

        assert_nothing_is_drawn(&output, 1);
        let told = format!("no example has the name `{unknown}`");
        assert!(output.errors.contains(&told), "{}", output.errors);
        assert!(output.errors.contains(nearest), "{}", output.errors);
    }
}

#[test]
fn an_example_that_fails_gives_the_place_of_its_fault() {
    let home = Home::named("draw-fails");
    let fails = "\n  (text (get (table :name \"결제\") :title))";
    home.write("init.scm", &example_with(fails));

    let output = draw(&home, &["줄"]);

    assert_nothing_is_drawn(&output, 1);
    let line_of_the_fault = "(text (get (table :name \"결제\") :title))";
    assert!(
        output.errors.starts_with("init.scm:2:"),
        "{}",
        output.errors
    );
    assert!(
        output.errors.contains(line_of_the_fault),
        "{}",
        output.errors
    );
}

#[test]
fn a_configuration_that_does_not_load_gives_the_error_of_the_check() {
    let home = Home::named("draw-not-loaded");
    for (name, first_form, told) in [
        ("unknown", "(frobnicate)", "unknown-name"),
        ("missing", "(load \"missing.scm\")", "missing.scm"),
        ("not-allowed", "(open-tab)", "not-allowed-here"),
    ] {
        let init = format!("{first_form}\n{}", example_with("(row)"));
        let folder = folder_with(&home, (name, &init)).display().to_string();
        let of_the_check = printed(&check(&home, &[&folder]));
        assert!(
            of_the_check.starts_with("init.scm:1:") && of_the_check.contains(told),
            "{of_the_check}"
        );

        for word in ["줄", "--list"] {
            let output = draw(&home, &[word, &folder]);

            assert_nothing_is_drawn(&output, 1);
            assert_eq!(output.errors, of_the_check, "{word}");
        }
    }
}

#[test]
fn without_an_appearance_a_node_is_light_and_a_window_as_its_view_says() {
    let init = format!("{} {DARK_WINDOW}", example_with(APPEARANCE_AS_A_TEXT));

    let node = document_of(("draw-node", &init), &["줄"]);
    let window = document_of(("draw-window", &init), &["창"]);

    assert_eq!(node.texts(), [":light"]);
    assert_eq!(background_of(&node), LIGHT_BACKGROUND);
    assert_eq!(background_of(&window), DARK_BACKGROUND);
}

#[test]
fn a_given_appearance_holds_for_a_node_and_for_a_window() {
    for (word, background, window) in [
        ("dark", DARK_BACKGROUND, LIGHT_WINDOW),
        ("light", LIGHT_BACKGROUND, DARK_WINDOW),
    ] {
        let init = format!("{} {window}", example_with(APPEARANCE_AS_A_TEXT));
        let given = |name| ["--appearance", word, name];

        let node = document_of(("draw-node-given", &init), &given("줄"));
        let window = document_of(("draw-window-given", &init), &given("창"));

        assert_eq!(node.texts(), [format!(":{word}")]);
        assert_eq!(background_of(&node), background);
        assert_eq!(background_of(&window), background);
    }
}

#[test]
fn a_wrong_call_is_told_how_the_tool_is_called() {
    let home = Home::named("draw-wrong");
    home.write("init.scm", &example_with("(row)"));
    let folder = home.configuration().display().to_string();

    for (arguments, told) in [
        (vec![], "the name"),
        (vec!["--appearance", "sepia", "줄"], "`sepia`"),
        (vec!["--appearance"], "light or dark"),
        (vec!["--appearance", "dark"], "the name"),
        (vec!["--every", "줄"], "`--every`"),
        (vec!["--appearance", "dark", "-줄"], "`-줄`"),
        (vec!["줄", &folder, "more"], "`more`"),
        (vec!["--list", &folder, "more"], "`more`"),
    ] {
        let output = draw(&home, &arguments);

        assert_nothing_is_drawn(&output, 2);
        for part in [
            told,
            "hanji draw [--appearance light|dark] <name> [folder]",
            "hanji draw --list [folder]",
        ] {
            assert!(output.errors.contains(part), "{}", output.errors);
        }
    }
}

#[test]
fn a_given_folder_that_does_not_exist_is_a_wrong_call_of_the_drawing() {
    let home = Home::named("draw-missing");
    let missing = home.path.join("missing").display().to_string();

    for word in ["줄", "--list"] {
        let output = draw(&home, &[word, &missing]);

        assert_nothing_is_drawn(&output, 2);
        assert!(
            output.errors.contains("does not exist"),
            "{}",
            output.errors
        );
    }
}

#[test]
fn the_drawing_calls_the_function_and_tells_its_message() {
    let home = Home::named("draw-message");
    let node = "(begin (log-message \"예시\") (row))";
    home.write("init.scm", &example_with(node));

    let output = draw(&home, &["줄"]);

    assert!(output.errors.contains("예시"), "{}", output.errors);
    assert_eq!(output.status, 0);
}

fn default_with_three_examples() -> Shipped {
    let examples = ["하나", "둘", "셋"].map(|name| example_with("(row)").replace('줄', name));
    shipped_with(&format!("{DEFAULT} {}", examples.concat()))
}

fn listed_beside_three((name, declared): (&str, &[&str])) -> Vec<String> {
    let home = Home::named(name);
    let examples = declared
        .iter()
        .map(|name| example_with("(row)").replace('줄', name));
    home.write("init.scm", &examples.collect::<String>());

    let output = draw_with(&default_with_three_examples(), (&home, &["--list"]));

    assert_eq!(output.status, 0, "{}", output.errors);
    printed(&output).lines().map(str::to_owned).collect()
}

#[test]
fn the_examples_of_the_user_are_listed_after_the_default_ones() {
    let listed = listed_beside_three(("list-added", &["내 줄", "내 창"]));

    assert_eq!(listed, ["하나", "둘", "셋", "내 줄", "내 창"]);
}

#[test]
fn an_example_in_the_place_of_a_default_one_is_listed_there() {
    let listed = listed_beside_three(("list-replaced", &["셋", "내 줄"]));

    assert_eq!(listed, ["하나", "둘", "셋", "내 줄"]);
}

#[test]
fn an_example_that_fails_to_build_is_listed() {
    let home = Home::named("list-fails");
    let fails = "(text (get (table :name \"결제\") :title))";
    home.write("init.scm", &example_with(fails));

    let output = draw(&home, &["--list"]);

    assert_eq!((output.errors.as_str(), output.status), ("", 0));
    assert_eq!(printed(&output), "줄\n");
}

#[test]
fn each_default_example_is_listed_and_drawn_without_a_configuration_of_the_user() {
    let home = Home::named("list-default");
    let empty = home.path.join("other");
    fs::create_dir_all(&empty).unwrap();
    let empty = empty.display().to_string();
    let shipped = shipped_by_hanji();

    let list = draw_with(&shipped, (&home, &["--list", &empty]));

    assert_eq!(list.status, 0);
    let list = printed(&list);
    let files = shipped.files.iter();
    let declared = files.map(|file| {
        let forms = ["\n(define-example", "\n(define-window-example"];
        forms.map(|form| file.text.matches(form).count())
    });
    let declared: usize = declared.flatten().sum();
    assert_eq!(list.lines().count(), declared, "{list}");
    for name in list.lines() {
        let output = draw_with(&shipped, (&home, &[name, &empty]));

        assert_eq!(output.status, 0, "{name}: {}", output.errors);
        assert_eq!(ReadDocument::of(&printed(&output)).title, name);
    }
}
