#![cfg(test)]

use std::fs::{self, metadata};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, UNIX_EPOCH};

use hanji_app::configuration::log::ConfigurationLog;
use hanji_protocol::answer::Refusal;

use crate::world::{Answer, Home, World, part_with};

const MEBIBYTE: usize = 1_024 * 1_024;
const MOST_BYTES_OF_BOTH_FILES: u64 = (2 * 1_024 + 64) * 1_024;

#[test]
fn a_configuration_that_comes_into_force_is_logged_with_its_files() {
    let world = World::with("(define a 1)");

    assert_eq!(
        world.log(),
        ["the configuration of the user is in force, read from init.scm"]
    );
}

#[test]
fn a_failure_is_logged_with_what_was_expected_and_found() {
    let mut world = World::with("");

    world.save("\n(set-options! :font-size 5)");

    let failure = world.failure();
    for text in [
        "init.scm:2:26: value: ",
        "expected a number from 6 to 72",
        "found the integer 5",
    ] {
        assert!(failure.contains(text), "{failure}");
    }
}

#[test]
fn a_text_and_a_refusal_of_a_command_are_logged_with_their_places() {
    let mut world =
        World::with("(define-command 'go (lambda ()\n(log-message \"before\")\n(open-tab)))");
    world
        .answers
        .push_back(Answer::Refuses(Refusal::TooManyTabs));
    world.forget();

    world.run("go");

    let [before, refused] = &world.log()[..] else {
        panic!("{:?}", world.log());
    };
    assert!(before.starts_with("init.scm:2:1: "), "{before}");
    assert!(before.contains("before"), "{before}");
    assert!(refused.starts_with("init.scm:3:1: "), "{refused}");
    assert!(refused.contains("too-many-tabs"), "{refused}");
}

#[test]
fn a_part_and_a_command_that_fail_are_logged_once_each() {
    let mut world = World::with(&format!(
        "(define-value 'mine 1)
         (define-command 'break (lambda () (set-value! 'mine \"a\")))
         (define-command 'go (lambda () (car '())))
         {}",
        part_with("\n(text (number->string (value 'mine)))")
    ));
    world.forget();

    world.run("break");
    world.run("go");

    let [part, command] = &world.log()[..] else {
        panic!("{:?}", world.log());
    };
    assert!(part.starts_with("init.scm:5:"), "{part}");
    assert!(command.starts_with("init.scm:3:"), "{command}");
    for text in [part, command] {
        assert!(text.contains(": type: ") && text.is_ascii(), "{text}");
    }
}

#[test]
fn a_line_end_in_a_text_is_written_as_two_signs() {
    let home = Home::named("log-of-two-lines");
    let log = ConfigurationLog::in_the_home(&home.path);

    log.write(UNIX_EPOCH + Duration::from_secs(1), "a\nb")
        .unwrap();

    let written = fs::read_to_string(&log.path).unwrap();
    assert!(written.starts_with("1970-01-01T00:00:01"), "{written}");
    assert!(written.ends_with(" a\\nb\n"), "{written}");
    assert_eq!(written.lines().count(), 1);
}

#[cfg(unix)]
#[test]
fn the_log_is_open_to_its_user_alone() {
    let home = Home::named("log-for-the-user");
    let log = ConfigurationLog::in_the_home(&home.path);
    log.write(UNIX_EPOCH, &"a".repeat(MEBIBYTE)).unwrap();
    log.write(UNIX_EPOCH, "b").unwrap();

    for path in [log.path.clone(), log.path.with_added_extension("1")] {
        let mode = metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{}", path.display());
    }
}

#[test]
fn the_two_files_of_the_log_stay_small() {
    let home = Home::named("log-without-end");
    let log = ConfigurationLog::in_the_home(&home.path);
    let text = "a".repeat(MEBIBYTE / 16);
    for _ in 0..160 {
        log.write(UNIX_EPOCH, &text).unwrap();
    }

    let paths = [log.path.clone(), log.path.with_added_extension("1")];
    let lengths = paths.map(|path| metadata(path).unwrap().len());

    assert!(lengths.iter().sum::<u64>() <= MOST_BYTES_OF_BOTH_FILES);
}

#[test]
fn a_full_log_takes_the_place_of_the_older_one() {
    let home = Home::named("log-that-is-full");
    let log = ConfigurationLog::in_the_home(&home.path);
    let older = log.path.with_added_extension("1");
    log.write(UNIX_EPOCH, "first").unwrap();
    fs::write(&older, "the oldest").unwrap();
    let full = "a".repeat(MEBIBYTE);
    fs::write(&log.path, &full).unwrap();

    log.write(UNIX_EPOCH, "further").unwrap();

    assert_eq!(fs::read_to_string(&older).unwrap(), full);
    let written = fs::read_to_string(&log.path).unwrap();
    assert_eq!(written.lines().count(), 1);
    assert!(written.ends_with(" further\n"), "{written}");
}

#[test]
fn a_text_past_64_kib_is_not_logged() {
    let world = World::after(
        "(let ((doubled (lambda (times)
                 (fold (lambda (index text) (string-append text text))
                       \"0123456789abcdef\"
                       (iota times)))))
           (log-message (string-append (doubled 12) (doubled 6))))",
    );

    let failure = world.failure();
    for part in [": value: ", "at most 64 KiB", "a string of 65 KiB"] {
        assert!(failure.contains(part), "{failure}");
    }
    assert_eq!(world.count_in_the_log("0123"), 0);
}
