#![cfg(test)]

use std::fs;

use hanji_app::configuration::folder::Folder;
use hanji_configuration::request::{LastingNotice, Notice};
use hanji_configuration::runtime::Start;

use crate::world::{DEFAULT, Home, World, language, read_of_the_user, three_tabs};

const IN_FORCE: &str = "the configuration of the user is in force, read from";

fn the_notice(world: &World) -> String {
    let [notice] = &world.notices()[..] else {
        panic!("{:?}", world.notices());
    };
    notice.clone()
}

fn faulty_lines(count: usize) -> String {
    "sett\n".repeat(count)
}

#[test]
fn one_line_is_told_with_its_place_its_kind_and_the_nearest_name() {
    let lines = "set font-size 15\nset color-background-show #d2e3ff";

    let world = World::of_hanji(&[("hanjirc", lines)]);

    assert_eq!(
        the_notice(&world),
        "설정의 1줄을 빼고 적용했어요. hanjirc:2:5 모르는 이름이에요. 비슷한 이름: color-background-shown"
    );
}

#[test]
fn a_line_without_a_nearest_name_is_told_with_its_place_and_its_kind() {
    let world = World::of_hanji(&[("hanjirc", "set theme dark")]);

    assert_eq!(
        the_notice(&world),
        "설정의 1줄을 빼고 적용했어요. hanjirc:1:5 모르는 이름이에요"
    );
}

#[test]
fn a_line_with_a_value_that_cannot_be_used_is_told_with_the_place_of_the_value() {
    let world = World::of_hanji(&[("hanjirc", "set font-size wide")]);

    assert_eq!(
        the_notice(&world),
        "설정의 1줄을 빼고 적용했어요. hanjirc:1:15 쓸 수 없는 값이에요"
    );
}

#[test]
fn a_line_beside_a_scheme_file_is_told_with_both_places() {
    let world = World::of_hanji(&[
        ("init.scm", "(set-options! :font-size 14)"),
        ("hanjirc", "set font-size 15"),
    ]);

    assert_eq!(
        the_notice(&world),
        "설정의 1줄을 빼고 적용했어요. init.scm:1:1, hanjirc:1:5 같은 이름을 두 번 정했어요"
    );
}

#[test]
fn the_lines_of_the_file_and_of_its_look_are_counted_and_the_first_that_is_read_is_named() {
    let look = "set size-row 54\n\nset size-lists 200";
    for (lines, count, place) in [
        ("look paper\n\n\nsett\n\nsett", 3, "looks/paper:3:5 "),
        ("sett\nlook paper", 2, "hanjirc:1:1 "),
    ] {
        let world = World::of_hanji(&[("hanjirc", lines), ("looks/paper", look)]);

        let notice = the_notice(&world);
        let sentence = format!("설정의 {count}줄을 빼고 적용했어요. ");
        assert!(notice.starts_with(&sentence), "{notice}");
        assert!(notice.contains(place), "{notice}");
    }
}

#[test]
fn a_file_that_is_applied_in_no_line_counts_as_one_line() {
    let no_text = [0xff, 0xfe];
    for (name, file) in [("no-text", "hanjirc"), ("no-text-in-a-look", "looks/paper")] {
        let home = Home::named(name);
        home.write("hanjirc", "look paper\nset font-size 15");
        home.write("looks/paper", "");
        fs::write(home.configuration().join(file), no_text).unwrap();
        let mut world = World::of_hanji(&[]);

        let read = Folder::of_the_user(&home.path).read(&language());
        world.runtime.take_the_files(read);
        world.settle();

        assert_eq!(
            the_notice(&world),
            format!("설정의 1줄을 빼고 적용했어요. {file}:1:1 쓰는 법에 맞지 않아요")
        );
    }
}

#[test]
fn the_notice_ends_when_the_line_is_put_right() {
    let mut world = World::of_hanji(&[("hanjirc", "set font-sise 15")]);
    world.forget();

    world.save_the_files(&[("hanjirc", "set font-size 15")]);

    assert_eq!(world.notices(), Vec::<String>::new());
    let ended = Notice::Ended(LastingNotice::LinesLeftOut);
    assert!(world.told().contains(&ended));
    assert_eq!(world.runtime.layers().options.font_size, Some(15.0));
}

#[test]
fn a_failed_reload_does_not_end_the_notice_of_the_lines_in_force() {
    let lines = ("hanjirc", "set font-sise 15");
    let mut world = World::of_hanji(&[lines]);
    world.forget();

    world.save_the_files(&[("init.scm", "(bind-key"), lines]);

    let told = world.told();
    assert!(
        matches!(
            &told[..],
            [Notice::Lasts(LastingNotice::ConfigurationFailed, _)]
        ),
        "{told:?}"
    );
}

#[test]
fn the_failure_of_the_files_is_told_over_the_lines_that_the_copy_leaves_out() {
    let start = Start::With {
        user: read_of_the_user(&[("init.scm", "(bind-key")]),
        copy: read_of_the_user(&[("hanjirc", "sett")]),
    };

    let world = World::started((DEFAULT, three_tabs()), start);

    let notices = world.notices();
    let [of_the_lines, of_the_files] = &notices[..] else {
        panic!("{notices:?}");
    };
    assert!(of_the_lines.starts_with("설정의 1줄을 빼고 적용했어요"));
    assert!(of_the_files.contains("마지막으로 적용된 설정을 써요"));
}

#[test]
fn each_line_is_logged_beside_the_files_that_were_read() {
    let mut world = World::of_hanji(&[]);
    world.forget();

    world.save_the_files(&[
        (
            "hanjirc",
            "look paper\nset font-sise 15\n\n\nset cursor-shape box",
        ),
        ("looks/paper", "set size-row 54"),
    ]);

    let log = world.log();
    let [in_force, second, fifth] = &log[..] else {
        panic!("{log:?}");
    };
    assert_eq!(*in_force, format!("{IN_FORCE} hanjirc, looks/paper"));
    for part in [
        "hanjirc:2:5: unknown-name: ",
        "expected the name of a setting",
        "found `font-sise`",
    ] {
        assert!(second.contains(part), "{second}");
    }
    assert!(fifth.starts_with("hanjirc:5:18: value: "), "{fifth}");
    assert!(log.iter().all(|line| line.is_ascii()), "{log:?}");
}

#[test]
fn the_log_takes_100_lines_and_the_count_of_the_others() {
    for (count, last) in [
        (100, None),
        (101, Some("lines left out that are not listed here: 1")),
        (150, Some("lines left out that are not listed here: 50")),
    ] {
        let world = World::of_hanji(&[("hanjirc", &faulty_lines(count))]);

        let log = world.log();
        let listed = log.iter().filter(|line| line.starts_with("hanjirc:"));
        let listed: Vec<&String> = listed.collect();
        assert_eq!(listed.len(), 100);
        assert!(listed[99].starts_with("hanjirc:100:1: "), "{}", listed[99]);
        let after_the_listed = log.iter().skip(101).map(String::as_str);
        assert_eq!(
            after_the_listed.collect::<Vec<_>>(),
            last.into_iter().collect::<Vec<_>>()
        );
        let sentence = format!("설정의 {count}줄을 빼고 적용했어요. ");
        assert!(the_notice(&world).starts_with(&sentence));
    }
}
