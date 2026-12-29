#![cfg(test)]

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::thread;
use std::time::{Duration, Instant};

use hanji_app::configuration::copy::KeptCopy;
use hanji_app::configuration::log::ConfigurationLog;
use hanji_app::configuration::on_disk::{ConfigurationOnDisk, Places};
use hanji_configuration::quiet::Quiet;
use hanji_configuration::request::{Effect, Notice, Origin};
use hanji_configuration::shipped::Shipped;

use crate::drawing::shipped_by_hanji;
use crate::world::{DEFAULT, Home, key, shipped_with, three_tabs};

const LONGEST_WAIT: Duration = Duration::from_secs(5);
const BINDS: &str = "(bind-key \"cmd+r\" 'new-tab)";

pub struct App {
    pub on_disk: ConfigurationOnDisk,
    pub effects: Vec<Effect>,
}

impl App {
    pub fn started(home: &Home) -> Self {
        Self::started_with(home, (DEFAULT, false))
    }

    pub fn started_with(home: &Home, (default, uses_it): (&str, bool)) -> Self {
        Self::shipping(shipped_with(default), (home, uses_it))
    }

    pub fn of_hanji(home: &Home) -> Self {
        Self::shipping(shipped_by_hanji(), (home, false))
    }

    fn shipping(shipped: Shipped, (home, uses_it): (&Home, bool)) -> Self {
        let on_disk = ConfigurationOnDisk::start(
            (shipped, three_tabs()),
            (Places::in_the_home(&home.path), uses_it),
            Instant::now(),
        )
        .unwrap();
        let mut app = Self {
            on_disk,
            effects: Vec::new(),
        };
        app.settle();
        assert_eq!(app.on_disk.failures(), Vec::<String>::new());
        app
    }

    pub fn settle(&mut self) {
        loop {
            self.on_disk.runtime.a_frame_is_due();
            self.effects.extend(self.on_disk.advance(Instant::now()));
            if !self.on_disk.runtime.has_work() {
                return;
            }
        }
    }

    pub fn binds(&self) -> bool {
        self.on_disk.runtime.binds(&key("cmd+r"))
    }

    pub fn waits_until(&mut self, is_done: impl Fn(&Self) -> bool) {
        let end = Instant::now() + LONGEST_WAIT;
        while !is_done(self) {
            assert!(Instant::now() < end, "nothing happened: {:?}", self.effects);
            thread::sleep(Duration::from_millis(10));
            self.settle();
        }
    }

    pub fn origins(&self) -> Vec<Origin> {
        let effects = self.effects.iter();
        effects
            .filter_map(|effect| {
                if let Effect::CameIntoForce { origin, .. } = effect {
                    Some(*origin)
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn notices(&self) -> usize {
        let is_shown = |effect: &&Effect| {
            matches!(
                effect,
                Effect::Tell(Notice::Lasts(..) | Notice::Happened(_))
            )
        };
        self.effects.iter().filter(is_shown).count()
    }
}

#[test]
fn a_user_without_a_folder_gets_the_default_configuration_and_no_folder() {
    let home = Home::named("no-folder");

    let app = App::started(&home);

    assert_eq!(app.origins(), [Origin::Default]);
    assert_eq!(app.notices(), 0);
    assert!(!home.configuration().exists());
}

#[test]
fn a_configuration_in_force_is_copied_outside_its_folder() {
    let home = Home::named("copied");
    home.write("init.scm", "(load \"look/keys.scm\")");
    home.write("look/keys.scm", BINDS);

    App::started(&home);

    let kept = KeptCopy::in_the_home(&home.path).folder;
    for file in ["init.scm", "look/keys.scm"] {
        let copy = fs::read_to_string(kept.join(file)).unwrap();
        assert_eq!(copy, home.text_of(file));
    }
    let inside = fs::read_dir(home.configuration()).unwrap().count();
    assert_eq!(inside, 2);
}

#[test]
fn the_copy_and_the_log_beside_the_records_of_a_holder_leave_the_places_in_the_home() {
    let home = Home::named("beside-the-records");
    home.write("init.scm", BINDS);
    let records = home.path.join("records");
    let places = Places::beside_the_records_in(&records, &home.path);
    let shipped = (shipped_with(DEFAULT), three_tabs());

    let mut on_disk = ConfigurationOnDisk::start(shipped, (places, false), Instant::now()).unwrap();
    while on_disk.runtime.has_work() {
        on_disk.advance(Instant::now());
    }

    let kept = fs::read_to_string(records.join("configuration").join("init.scm")).unwrap();
    assert_eq!(kept, BINDS);
    assert!(records.join("logs").join("configuration.log").is_file());
    assert!(!KeptCopy::in_the_home(&home.path).folder.exists());
    assert!(!ConfigurationLog::in_the_home(&home.path).path.exists());
}

#[test]
fn files_that_broke_while_the_app_was_closed_give_way_to_the_copy() {
    let home = Home::named("broken-while-closed");
    home.write("init.scm", BINDS);
    App::started(&home);
    home.write("init.scm", "(bind-key");

    let app = App::started(&home);

    assert_eq!(app.origins(), [Origin::Copy]);
    assert!(app.binds());
    assert_eq!(app.notices(), 1);
}

#[test]
fn the_argument_for_the_default_configuration_reads_no_file() {
    let home = Home::named("default-by-argument");
    home.write("init.scm", "(bind-key");

    let app = App::started_with(&home, (DEFAULT, true));

    assert_eq!(app.origins(), [Origin::Default]);
    assert_eq!(app.notices(), 0);
}

#[test]
fn a_saved_file_is_applied() {
    let home = Home::named("saved");
    home.write("init.scm", "(load \"keys.scm\")");
    home.write("keys.scm", "");
    let mut app = App::started(&home);
    let start = Instant::now();

    home.write("keys.scm", BINDS);
    app.waits_until(App::binds);

    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn files_that_are_saved_in_a_row_are_read_once() {
    let home = Home::named("in-a-row");
    home.write("init.scm", "");
    let mut app = App::started(&home);

    home.write("init.scm", "(load \"a.scm\")");
    app.settle();
    home.write("a.scm", "(load \"b.scm\")");
    app.settle();
    home.write("b.scm", BINDS);
    app.waits_until(App::binds);

    assert_eq!(app.origins(), [Origin::User, Origin::User]);
    assert_eq!(app.notices(), 0);
}

fn replace(home: &Home, text: &str) {
    home.write("init.scm.new", text);
    let new = home.configuration().join("init.scm.new");
    fs::rename(new, home.configuration().join("init.scm")).unwrap();
}

#[test]
fn a_file_that_an_editor_replaces_is_applied_each_time() {
    let home = Home::named("replaced");
    home.write("init.scm", "");
    let mut app = App::started(&home);

    replace(&home, BINDS);
    app.waits_until(App::binds);
    replace(&home, "");
    app.waits_until(|app| !app.binds());
}

#[cfg(unix)]
#[test]
fn a_file_behind_a_link_is_applied() {
    let home = Home::named("linked");
    let repository = home.path.join("repository");
    fs::create_dir_all(&repository).unwrap();
    fs::create_dir_all(home.configuration()).unwrap();
    let file = repository.join("hanji.scm");
    fs::write(&file, "").unwrap();
    symlink(&file, home.configuration().join("init.scm")).unwrap();
    let mut app = App::started(&home);

    fs::write(&file, BINDS).unwrap();

    app.waits_until(App::binds);
}

#[test]
fn a_missing_file_that_appears_is_applied() {
    let home = Home::named("appears");
    home.write("init.scm", "(load \"keys.scm\")");
    let mut app = App::started(&home);
    assert_eq!(app.origins(), [Origin::Default]);

    home.write("keys.scm", BINDS);

    app.waits_until(App::binds);
}

#[test]
fn a_loaded_file_that_goes_away_is_a_failure() {
    let home = Home::named("goes-away");
    home.write("init.scm", "(load \"keys.scm\")");
    home.write("keys.scm", BINDS);
    let mut app = App::started(&home);

    fs::remove_file(home.configuration().join("keys.scm")).unwrap();
    app.waits_until(|app| app.notices() > 0);

    assert!(app.binds());
}

#[test]
fn the_first_configuration_is_applied_while_the_app_runs() {
    let home = Home::named("first");
    let mut app = App::started(&home);

    home.write("init.scm", BINDS);

    app.waits_until(App::binds);
}

#[test]
fn a_configuration_that_was_read_is_in_force_within_a_second() {
    let home = Home::named("from-reading-to-use");
    home.write("init.scm", BINDS);
    let start = Instant::now();

    let app = App::started(&home);

    assert!(app.binds());
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn changes_that_do_not_stop_are_read_one_second_after_the_first() {
    let first = Instant::now();
    let mut quiet = Quiet::default();
    let mut read_at = Vec::new();

    for tenth in 0..=12 {
        let now = first + Duration::from_millis(100 * tenth);
        if quiet.is_time_to_read(now) {
            read_at.push(tenth);
        }
        quiet.note_a_change(now);
    }

    assert_eq!(read_at, [10]);
}

#[test]
fn the_log_holds_a_line_for_a_configuration_in_force() {
    let home = Home::named("logged");

    App::started(&home);

    let log = ConfigurationLog::in_the_home(&home.path);
    let written = fs::read_to_string(log.path).unwrap();
    assert!(
        written.ends_with("the default configuration is in force\n"),
        "{written}"
    );
}
