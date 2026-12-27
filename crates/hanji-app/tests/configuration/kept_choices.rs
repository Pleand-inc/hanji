#![cfg(test)]

use std::fs;
#[cfg(unix)]
use std::fs::Permissions;
#[cfg(unix)]
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::sync::mpsc::{TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_app::configuration::folder::Folder;
use hanji_configuration::definitions::Order;
use hanji_configuration::options::Options;
use hanji_configuration::request::NotKept;
use hanji_lisp::Data;

use crate::disk::App;
use crate::tools::check;
use crate::world::{DEFAULT, Home, word};

const KEEPS: &str = "(define-command 'keep (lambda (option value) (save-option option value)))";
const BINDS: &str = "(bind-key \"cmd+r\" 'new-tab)";
const SIZE: &str = ":font-size";
const FILE: &str = "settings.scm";

fn started(home: &Home) -> App {
    App::started_with(home, (&format!("{DEFAULT} {KEEPS}"), false))
}

fn choose(app: &mut App, option: &str, value: Data) {
    app.on_disk.runtime.run(Order {
        command: "keep".to_owned(),
        arguments: vec![word(option), value],
    });
    app.settle();
}

fn options(app: &App) -> &Options {
    &app.on_disk.runtime.layers().options
}

fn keep_the_size(home: &Home, size: i64) -> Result<(), NotKept> {
    Folder::of_the_user(&home.path).keep_an_option((SIZE, &Data::Integer(size)))
}

fn with_the_size(size: i64) -> String {
    format!("(set-options! {SIZE} {size})\n")
}

#[cfg(unix)]
fn allow(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

#[test]
fn the_first_choice_makes_the_file_of_the_settings_alone_and_holds_at_the_next_start() {
    let home = Home::named("kept-first");
    let mut app = started(&home);
    let start = Instant::now();

    choose(&mut app, ":copy-on-select", Data::Boolean(false));
    app.waits_until(|app| options(app).copies_on_select == Some(false));

    assert!(start.elapsed() < Duration::from_secs(2));
    let entries = fs::read_dir(home.configuration()).unwrap();
    let names: Vec<_> = entries.map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, [FILE]);
    assert_eq!(options(&started(&home)).copies_on_select, Some(false));
}

#[test]
fn a_second_choice_leaves_the_first_in_force_and_the_check_passes() {
    let home = Home::named("kept-second");
    home.write(FILE, &with_the_size(16));
    let mut app = started(&home);

    choose(&mut app, ":notifications", Data::Boolean(false));
    app.waits_until(|app| options(app).notifications == Some(false));

    assert_eq!(options(&app).font_size, Some(16.0));
    assert_eq!(check(&home, &[]).status, 0);
}

#[test]
fn an_option_that_the_settings_do_not_offer_stays_in_the_file() {
    let home = Home::named("kept-other");
    home.write(FILE, "(set-options! :new-tab-command '(\"codex\"))");

    keep_the_size(&home, 16).unwrap();

    let kept = "(set-options!\n :new-tab-command '(\"codex\")\n :font-size 16)\n";
    assert_eq!(home.text_of(FILE), kept);
}

#[test]
fn a_choice_changes_no_file_of_the_person() {
    let home = Home::named("kept-beside");
    let of_the_person = [("init.scm", "(load \"keys.scm\")"), ("keys.scm", BINDS)];
    for (file, text) in of_the_person {
        home.write(file, text);
    }
    let mut app = started(&home);

    choose(&mut app, SIZE, Data::Integer(16));
    app.waits_until(|app| options(app).font_size == Some(16.0));

    for (file, text) in of_the_person {
        assert_eq!(home.text_of(file), text);
    }
    assert!(app.binds());
}

#[test]
fn a_choice_beside_a_broken_file_comes_into_force_with_the_repaired_one() {
    let home = Home::named("kept-broken");
    home.write("init.scm", BINDS);
    let mut app = started(&home);
    home.write("init.scm", "(bind-key \"cmd+r\" 'new-tab");
    app.waits_until(|app| app.notices() > 0);

    choose(&mut app, SIZE, Data::Integer(15));

    assert_eq!(home.text_of(FILE), with_the_size(15));
    assert_eq!(options(&app).font_size, Some(14.0));

    let start = Instant::now();
    home.write("init.scm", BINDS);
    app.waits_until(|app| options(app).font_size == Some(15.0));
    assert!(start.elapsed() < Duration::from_secs(2));
}

fn is_whole_at_each_reading(home: &Home, read: &Path) {
    let texts = [15, 16].map(with_the_size);
    let (done, is_done) = channel::<()>();
    let allowed = &texts;
    thread::scope(|scope| {
        let reader = scope.spawn(move || {
            let mut readings = 0_usize;
            while is_done.try_recv() == Err(TryRecvError::Empty) {
                let text = fs::read_to_string(read).unwrap();
                assert!(allowed.contains(&text), "{text}");
                readings += 1;
            }
            readings
        });
        for size in [16, 15].into_iter().cycle().take(100).chain([16]) {
            keep_the_size(home, size).unwrap();
        }
        done.send(()).unwrap();
        assert!(reader.join().unwrap() > 0);
    });
    assert_eq!(fs::read_to_string(read).unwrap(), texts[1]);
}

#[test]
fn a_reader_finds_the_file_whole_at_each_moment() {
    let home = Home::named("kept-whole");
    home.write(FILE, &with_the_size(15));

    is_whole_at_each_reading(&home, &home.configuration().join(FILE));

    assert_eq!(fs::read_dir(home.configuration()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn the_file_behind_a_link_is_written_whole_and_the_link_stays() {
    let home = Home::named("kept-linked");
    let kept = home.path.join("dotfiles");
    fs::create_dir_all(&kept).unwrap();
    fs::create_dir_all(home.configuration()).unwrap();
    let file = kept.join(FILE);
    fs::write(&file, with_the_size(15)).unwrap();
    let link = home.configuration().join(FILE);
    symlink(&file, &link).unwrap();

    is_whole_at_each_reading(&home, &file);

    assert_eq!(fs::read_link(&link).unwrap(), file);
}

#[test]
fn a_file_that_holds_something_else_is_not_written_over() {
    let home = Home::named("kept-else");
    for held in [BINDS, "(set-options! :new-tab-command (claude-command))"] {
        home.write(FILE, held);
        let mut app = started(&home);

        choose(&mut app, SIZE, Data::Integer(16));

        assert_eq!(home.text_of(FILE), held);
        assert_eq!(options(&app).font_size, Some(14.0));
        assert_eq!(app.notices(), 1);
        assert_eq!(keep_the_size(&home, 16), Err(NotKept::NotRead));
    }
}

#[cfg(unix)]
#[test]
fn a_file_that_may_not_be_read_is_not_written_over() {
    let home = Home::named("kept-unread");
    home.write(FILE, &with_the_size(15));
    let file = home.configuration().join(FILE);
    allow(&file, 0o000);

    let answer = keep_the_size(&home, 16);

    allow(&file, 0o644);
    assert_eq!(answer, Err(NotKept::NotRead));
    assert_eq!(home.text_of(FILE), with_the_size(15));
}

#[cfg(unix)]
#[test]
fn a_folder_that_may_not_be_written_to_keeps_no_value() {
    let home = Home::named("kept-not-allowed");
    fs::create_dir_all(home.configuration()).unwrap();
    allow(&home.configuration(), 0o555);
    let mut app = started(&home);

    choose(&mut app, SIZE, Data::Integer(15));

    allow(&home.configuration(), 0o755);
    assert_eq!(options(&app).font_size, Some(14.0));
    assert_eq!(app.notices(), 1);
    assert!(!home.configuration().join(FILE).exists());
}

#[cfg(unix)]
#[test]
fn a_file_whose_new_bytes_cannot_be_written_keeps_the_old_ones() {
    let home = Home::named("kept-no-room");
    home.write(FILE, &with_the_size(14));
    let in_the_way = home.configuration().join("settings.scm.hanji-new");
    fs::create_dir_all(&in_the_way).unwrap();

    let answer = keep_the_size(&home, 15);

    assert_eq!(answer, Err(NotKept::NotSaved(ErrorKind::IsADirectory)));
    assert!(in_the_way.is_dir());
    assert_eq!(home.text_of(FILE), with_the_size(14));
}
