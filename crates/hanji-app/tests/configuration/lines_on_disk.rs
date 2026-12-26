#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use hanji_configuration::color::color_written;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::request::{Effect, LastingNotice, Notice, Origin};
use hanji_configuration::tree::{Length, Node, PlaceName};
use hanji_lisp::Kind;

use crate::disk::App;
use crate::world::{Home, at, places_and_kinds};

const TIME_FOR_A_SAVED_FILE: Duration = Duration::from_secs(2);
const ONE_MEBIBYTE: usize = 1_048_576;
const BINDS: &str = "(bind-key \"cmd+r\" 'new-tab)";

fn nodes_of(app: &App, part: PartName) -> Vec<Node> {
    app.on_disk
        .runtime
        .trees()
        .of(part)
        .unwrap()
        .nodes()
        .to_vec()
}

fn height_of_a_row(app: &App) -> Option<Length> {
    let mut nodes = nodes_of(app, PartName::AgentList).into_iter();
    nodes
        .find(|node| node.moves_tab.is_some())
        .unwrap()
        .style
        .height
}

fn has_rows_of(points: f32) -> impl Fn(&App) -> bool {
    move |app| height_of_a_row(app) == Some(Length::Points(points))
}

fn panel(app: &App) -> Option<Color> {
    let mut nodes = nodes_of(app, PartName::Window).into_iter();
    nodes
        .find(|node| node.place() == Some(PlaceName::AgentList))
        .unwrap()
        .style
        .background
}

fn has_the_panel(written: &str) -> impl Fn(&App) -> bool {
    let color = color_written(written);
    move |app| panel(app) == color
}

fn size_of_the_letters(app: &App) -> Option<f32> {
    app.on_disk.runtime.layers().options.font_size
}

fn left_out(app: &App) -> Vec<(String, Kind)> {
    places_and_kinds(app.on_disk.runtime.layers().lines.left_out())
}

fn last_word_on_the_lines_left_out(app: &App) -> Option<&Notice> {
    let notices = app.effects.iter().filter_map(|effect| {
        if let Effect::Tell(notice) = effect {
            Some(notice)
        } else {
            None
        }
    });
    notices
        .filter(|notice| {
            matches!(
                notice,
                Notice::Lasts(LastingNotice::LinesLeftOut, _)
                    | Notice::Ended(LastingNotice::LinesLeftOut)
            )
        })
        .last()
}

fn is_in_time(app: &mut App, is_done: impl Fn(&App) -> bool) {
    let start = Instant::now();
    app.waits_until(is_done);
    assert!(start.elapsed() < TIME_FOR_A_SAVED_FILE);
}

#[test]
fn a_file_of_lines_that_is_saved_while_the_app_runs_is_applied() {
    let home = Home::named("lines-saved");
    home.write("init.scm", "");
    let mut app = App::of_hanji(&home);
    assert!(has_rows_of(46.0)(&app));

    home.write("hanjirc", "set size-row 54");

    is_in_time(&mut app, has_rows_of(54.0));
}

#[test]
fn a_look_that_is_saved_while_the_app_runs_is_applied() {
    let home = Home::named("look-saved");
    home.write("hanjirc", "look paper");
    home.write("looks/paper", "set color-background-panel #fbf7ee");
    let mut app = App::of_hanji(&home);
    assert!(has_the_panel("#fbf7ee")(&app));

    home.write("looks/paper", "set color-background-panel #d2e3ff");

    is_in_time(&mut app, has_the_panel("#d2e3ff"));
}

#[test]
fn a_missing_look_that_appears_is_applied_and_ends_its_notice() {
    let home = Home::named("look-appears");
    home.write("hanjirc", "look paper");
    let mut app = App::of_hanji(&home);
    assert_eq!(left_out(&app), [at("hanjirc:1:6", Kind::File)]);
    let notice = last_word_on_the_lines_left_out(&app);
    assert!(matches!(notice, Some(Notice::Lasts(..))), "{notice:?}");

    home.write("looks/paper", "set size-row 54");

    is_in_time(&mut app, has_rows_of(54.0));
    assert_eq!(left_out(&app), []);
    let notice = last_word_on_the_lines_left_out(&app);
    assert_eq!(notice, Some(&Notice::Ended(LastingNotice::LinesLeftOut)));
}

#[test]
fn a_look_that_goes_away_gives_the_default_values_back() {
    let home = Home::named("look-goes-away");
    home.write("hanjirc", "look paper");
    home.write("looks/paper", "set size-row 54");
    let mut app = App::of_hanji(&home);
    assert!(has_rows_of(54.0)(&app));

    fs::remove_file(home.configuration().join("looks/paper")).unwrap();

    is_in_time(&mut app, has_rows_of(46.0));
    assert_eq!(left_out(&app), [at("hanjirc:1:6", Kind::File)]);
}

#[test]
fn a_file_of_lines_that_goes_away_gives_the_default_size_back_without_a_notice() {
    let home = Home::named("lines-go-away");
    home.write("hanjirc", "set font-size 15");
    let mut app = App::of_hanji(&home);
    assert_eq!(size_of_the_letters(&app), Some(15.0));

    fs::remove_file(home.configuration().join("hanjirc")).unwrap();

    is_in_time(&mut app, |app| size_of_the_letters(app) == Some(14.0));
    assert_eq!(app.notices(), 0);
}

#[test]
fn the_copy_brings_its_own_lines_and_look_back() {
    let home = Home::named("lines-in-the-copy");
    home.write("init.scm", BINDS);
    home.write("hanjirc", "set font-size 15\nlook paper");
    home.write("looks/paper", "set size-row 54");
    App::of_hanji(&home);
    home.write("init.scm", "(bind-key");
    home.write("hanjirc", "set font-size 18\nlook paper");
    home.write("looks/paper", "set size-row 60");

    let app = App::of_hanji(&home);

    assert_eq!(app.origins(), [Origin::Copy]);
    assert!(app.binds());
    assert_eq!(size_of_the_letters(&app), Some(15.0));
    assert!(has_rows_of(54.0)(&app));
}

#[test]
fn a_file_that_is_too_large_or_no_text_is_applied_in_no_line() {
    let too_large = b"set size-row 54\n".repeat(ONE_MEBIBYTE / 16 + 1);
    let no_text = b"set size-row 54\n\xff".to_vec();
    for (file, size) in [("hanjirc", 14.0), ("looks/paper", 15.0)] {
        for (bytes, place) in [(&too_large, "1:1"), (&no_text, "2:1")] {
            let home = Home::named("lines-not-taken");
            home.write("init.scm", BINDS);
            home.write("hanjirc", "look paper\nset font-size 15");
            home.write("looks/paper", "");
            fs::write(home.configuration().join(file), bytes).unwrap();

            let app = App::of_hanji(&home);

            assert_eq!(left_out(&app), [at(&format!("{file}:{place}"), Kind::Read)]);
            assert!(app.binds(), "{file}");
            assert!(has_rows_of(46.0)(&app), "{file}");
            assert_eq!(size_of_the_letters(&app), Some(size), "{file}");
        }
    }
}

#[test]
fn a_file_that_the_person_may_not_read_is_applied_in_no_line() {
    for (file, place) in [("hanjirc", "hanjirc:1:1"), ("looks/paper", "hanjirc:1:6")] {
        let home = Home::named("lines-not-readable");
        home.write("init.scm", BINDS);
        home.write("hanjirc", "look paper");
        home.write("looks/paper", "set size-row 54");
        let path = home.configuration().join(file);
        fs::set_permissions(path, Permissions::from_mode(0o000)).unwrap();

        let app = App::of_hanji(&home);

        assert_eq!(left_out(&app), [at(place, Kind::File)], "{file}");
        assert!(app.binds(), "{file}");
        assert!(has_rows_of(46.0)(&app), "{file}");
    }
}
