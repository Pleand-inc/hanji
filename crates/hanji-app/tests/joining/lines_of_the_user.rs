#![cfg(test)]

use hanji_protocol::screen::Modes;

use crate::configurations::{save, that_reads_again};
use crate::menus_of_commands::last_menu;
use crate::pressed_keys::command;
use crate::settings::shown::{opened_with, shown_in, started_with, write_a_file};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, no_modes, tabs};

const SIZE: &str = "글자 크기";
const FAULTY: &str = "set font-size 18\nset font-sise 15";
const A_MINUTE: u64 = 60_000;

fn drawn_size(world: &World) -> String {
    world.session.app.fonts.size().to_string()
}

fn with_a_line_left_out() -> World {
    let mut world = that_reads_again(tabs(1));
    write_a_file(&world, ("hanjirc", FAULTY));
    save(&mut world, "");
    assert!(tells_of_the_line(&world), "{:?}", world.notice());
    world
}

fn tells_of_the_line(world: &World) -> bool {
    world.notice().is_some_and(|notice| {
        notice.starts_with("설정의 1줄을 빼고 적용했어요") && notice.contains("hanjirc:2:5")
    })
}

#[test]
fn a_row_shows_the_size_of_a_line_with_its_file_and_offers_nothing() {
    let world = opened_with(tabs(1), &[("hanjirc", "set font-size 15")]);

    assert_eq!(shown_in(&world, SIZE), ["hanjirc에서 정한 값이에요: 15"]);
    assert_eq!(drawn_size(&world), "15");
}

#[test]
fn a_row_offers_its_steps_beside_a_line_that_was_left_out() {
    let world = opened_with(tabs(1), &[("hanjirc", "set font-size 5")]);

    assert_eq!(shown_in(&world, SIZE), ["14", "작게", "크게"]);
}

#[test]
fn the_notice_of_a_line_that_was_left_out_stays_for_a_minute() {
    let mut world = with_a_line_left_out();

    world.wait(A_MINUTE);

    assert!(tells_of_the_line(&world), "{:?}", world.notice());
}

#[test]
fn a_click_takes_the_notice_away_and_leaves_the_lines_in_force() {
    let mut world = with_a_line_left_out();

    world.click_the_notice();

    assert_eq!(world.notice(), None);
    assert_eq!(drawn_size(&world), "18");
}

#[test]
fn the_notice_goes_away_when_the_line_is_put_right() {
    let mut world = with_a_line_left_out();

    write_a_file(&world, ("hanjirc", "set font-size 18"));
    save(&mut world, "");

    assert_eq!(world.notice(), None);
}

#[test]
fn a_key_that_a_line_takes_away_runs_nothing_and_reaches_no_program() {
    for (lines, opens_the_menu) in [("", true), ("unbind cmd+o", false)] {
        let mut world = started_with(tabs(1), &[("hanjirc", lines)]);
        world.use_modes(
            10,
            Modes {
                keyboard_flags: 31,
                ..no_modes()
            },
        );
        world.forget();

        world.press_and_let_go(command("o"));

        assert_eq!(world.typed(10), "", "{lines}");
        assert_eq!(changes(&world), NO_CHANGE, "{lines}");
        assert_eq!(last_menu(&world).is_some(), opens_the_menu, "{lines}");
    }
}
