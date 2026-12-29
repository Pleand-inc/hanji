#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_app::configuration::copy::KeptCopy;
use hanji_app::configuration::log::ConfigurationLog;
use hanji_configuration::request::Origin;
use hanji_lisp::Kind;
use hanji_protocol::relay::RelayHost;

use crate::disk::App;
use crate::world::{DEFAULT, Home, at, places_and_kinds};

const NAMES_THE_RELAY: &str = "set relay relay.example.org";
const BROKEN: &str = "(bind-key";

fn relay_of(app: &App) -> Option<&str> {
    app.on_disk.relay().map(RelayHost::as_written)
}

fn size_of_the_text(app: &App) -> Option<f32> {
    app.on_disk.runtime.layers().options.font_size
}

fn left_out(app: &App) -> Vec<(String, Kind)> {
    places_and_kinds(app.on_disk.runtime.layers().lines.left_out())
}

fn that_named_the_relay(name: &str) -> Home {
    let home = Home::named(name);
    home.write("hanjirc", NAMES_THE_RELAY);
    assert_eq!(relay_of(&App::started(&home)), Some("relay.example.org"));
    home
}

fn file_of_the_relay(home: &Home) -> PathBuf {
    KeptCopy::in_the_home(&home.path)
        .folder
        .with_added_extension("relay")
}

#[test]
fn a_line_and_a_scheme_file_name_the_relay_on_each_system() {
    for (file, text) in [
        ("hanjirc", "set relay relay.example.org\nset font-size 15\n"),
        (
            "init.scm",
            r#"(set-options! :relay "relay.example.org" :font-size 15)"#,
        ),
    ] {
        let home = Home::named(&format!("names-the-relay-{file}"));
        home.write(file, text);

        let app = App::started(&home);

        assert_eq!(app.origins(), [Origin::User], "{file}");
        assert_eq!(left_out(&app), [], "{file}");
        assert_eq!(relay_of(&app), Some("relay.example.org"), "{file}");
        assert_eq!(size_of_the_text(&app), Some(15.0), "{file}");
    }
}

#[test]
fn a_line_whose_name_is_no_relay_is_left_out_alone() {
    let home = Home::named("refused-relay-of-a-line");
    home.write(
        "hanjirc",
        "set relay https://relay.example.org\nset font-size 15\n",
    );

    let app = App::started(&home);

    assert_eq!(left_out(&app), [at("hanjirc:1:11", Kind::Value)]);
    assert_eq!(relay_of(&app), None);
    assert_eq!(size_of_the_text(&app), Some(15.0));
}

#[test]
fn a_scheme_file_whose_name_is_no_relay_ends_the_loading() {
    let home = Home::named("refused-relay-of-scheme");
    home.write(
        "init.scm",
        r#"(set-options! :relay "https://relay.example.org")"#,
    );

    let app = App::started(&home);

    assert_eq!(app.origins(), [Origin::Default]);
    assert_eq!(app.notices(), 1);
    let log = fs::read_to_string(ConfigurationLog::in_the_home(&home.path).path).unwrap();
    assert!(log.contains("init.scm:1:22"), "{log}");
}

#[test]
fn the_last_relay_of_the_person_is_kept_under_the_default_configuration() {
    let by_the_argument: fn(&Home) -> App = |home| App::started_with(home, (DEFAULT, true));
    let without_files: fn(&Home) -> App = |home| {
        fs::remove_dir_all(home.configuration()).unwrap();
        App::started(home)
    };
    let without_a_copy: fn(&Home) -> App = |home| {
        home.write("init.scm", BROKEN);
        fs::remove_dir_all(KeptCopy::in_the_home(&home.path).folder).unwrap();
        App::started(home)
    };
    for (name, starts) in [
        ("kept-relay-argument", by_the_argument),
        ("kept-relay-files", without_files),
        ("kept-relay-copy", without_a_copy),
    ] {
        let home = that_named_the_relay(name);

        let app = starts(&home);

        assert_eq!(app.origins(), [Origin::Default], "{name}");
        assert_eq!(relay_of(&app), Some("relay.example.org"), "{name}");
    }
}

#[test]
fn a_configuration_of_the_person_without_a_relay_is_kept_as_one_without() {
    let home = that_named_the_relay("kept-relay-taken-away");
    home.write("hanjirc", "set relay off");
    assert_eq!(relay_of(&App::started(&home)), None);

    let app = App::started_with(&home, (DEFAULT, true));

    assert_eq!(relay_of(&app), None);
}

#[test]
fn a_kept_relay_that_is_no_name_is_none() {
    let home = that_named_the_relay("kept-relay-damaged");
    fs::write(file_of_the_relay(&home), "relay example").unwrap();

    let app = App::started_with(&home, (DEFAULT, true));

    assert_eq!(relay_of(&app), None);
}

#[test]
fn a_relay_that_cannot_be_kept_is_in_use_and_is_told_in_the_log() {
    let home = that_named_the_relay("kept-relay-not-written");
    let mut app = App::started(&home);
    let file = file_of_the_relay(&home);
    fs::remove_file(&file).unwrap();
    fs::create_dir_all(file.join("in-the-way")).unwrap();

    home.write("hanjirc", "set relay other.example.org");
    app.waits_until(|app| relay_of(app) == Some("other.example.org"));

    let failures = app.on_disk.failures();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("the relay of the configuration was not kept"));
}
