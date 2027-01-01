#![cfg(test)]

use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;

use super::palette::{
    ANOTHER_FOLDER, CLOSES, DRAWER, NEW_TAB, SETTINGS, chosen, click_the_row, is_open, on_the_row,
    opened_over, opened_with_the_init, press_the_key_of_the_palette, rows, text_of_the_field,
    write,
};
use crate::menus_of_commands::{last_menu, point_of_the_last_menu};
use crate::pressed_keys::{ENTER, named, released, repeated};
use crate::settings::shown::{are_open, opened_with as with_open_settings, started_with};
use crate::typing::{NO_CHANGE, changes};
use crate::world::{World, tab, tabs, with_a_drawer};

const ENTER_OF_THE_KEYPAD: u16 = 0x4C;
const REPEATS_IN_TWO_SECONDS: usize = 60;
pub const COUNTS_ITS_RUNS: &str =
    "(define-command 'count :title \"세기\" (lambda () (log-message \"it ran\")))";

pub fn count_of_the_runs(world: &World) -> usize {
    world
        .log_of_the_configuration()
        .lines()
        .filter(|line| line.contains("it ran"))
        .count()
}

fn run(world: &mut World, title: &str) {
    write(world, title);
    assert_eq!(chosen(world), Some(title));
    world.press_and_let_go(named(ENTER));
}

fn opens_one_tab(world: &mut World) {
    assert!(!is_open(world));
    assert!(matches!(changes(world)[..], [TabChange::Open(_)]));
    world.holder.take_the_tabs(tabs(2));
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn return_runs_the_chosen_command_and_closes_the_palette() {
    for code in [ENTER, ENTER_OF_THE_KEYPAD] {
        let mut world = opened_over(tabs(1));
        write(&mut world, NEW_TAB);

        world.press_and_let_go(named(code));

        opens_one_tab(&mut world);
        assert_eq!(world.typed(10), "");
    }
}

#[test]
fn a_return_that_ends_a_composition_runs_the_command_with_its_text() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "새 ");
    world.compose("탭");

    world.tell_at_once(vec![
        Told::Text("탭".to_owned()),
        Told::Composition(String::new()),
        Told::Key(named(ENTER)),
    ]);
    world.settle();

    opens_one_tab(&mut world);
}

#[test]
fn a_click_runs_the_command_of_its_row_while_another_one_is_chosen() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "서랍 ");
    world.move_to((on_the_row(&world, CLOSES), &[]));
    assert_eq!(chosen(&world), Some(CLOSES));

    click_the_row(&mut world, DRAWER);

    assert!(!is_open(&world));
    assert!(matches!(
        changes(&world)[..],
        [TabChange::OpenDrawer { .. }]
    ));
}

#[test]
fn a_command_that_opens_a_menu_opens_it_where_its_key_does_and_a_click_at_the_pointer() {
    let mut by_return = opened_over(tabs(1));
    run(&mut by_return, ANOTHER_FOLDER);
    let mut by_a_click = opened_over(tabs(1));
    let point = on_the_row(&by_a_click, ANOTHER_FOLDER);
    by_a_click.click(1, (point, &[]));

    let terminals = by_return.area_of_the_terminal(0);
    let corner = Point {
        x: terminals.x,
        y: terminals.y,
    };
    for (world, place) in [(&by_return, corner), (&by_a_click, point)] {
        assert!(!is_open(world));
        assert!(last_menu(world).is_some());
        assert_eq!(point_of_the_last_menu(world), Some(place));
    }
}

#[test]
fn the_command_for_the_settings_opens_them() {
    let mut world = opened_over(tabs(1));

    run(&mut world, SETTINGS);

    assert!(!is_open(&world) && are_open(&world));
}

#[test]
fn a_command_finds_what_had_the_keyboard_before_the_palette() {
    let mut world = started_with(vec![with_a_drawer(tab(1))], &[]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    press_the_key_of_the_palette(&mut world);
    run(&mut world, CLOSES);
    let drawer = TabChange::CloseDrawer { tab: TabNumber(1) };
    assert_eq!(changes(&world), [&drawer]);

    let mut world = with_open_settings(tabs(1), &[]);
    press_the_key_of_the_palette(&mut world);
    run(&mut world, CLOSES);
    assert!(!is_open(&world) && !are_open(&world));
    assert_eq!(changes(&world), NO_CHANGE);
}

#[test]
fn a_return_that_is_held_runs_one_command_and_no_program_gets_it() {
    let mut world = opened_with_the_init(tabs(1), COUNTS_ITS_RUNS);
    write(&mut world, "세기");

    world.press(named(ENTER));
    for _ in 0..REPEATS_IN_TWO_SECONDS {
        world.press(repeated(named(ENTER)));
    }
    world.press(released(named(ENTER)));

    assert!(!is_open(&world));
    assert_eq!(count_of_the_runs(&world), 1);
    assert_eq!(world.typed(10), "");
}

#[test]
fn return_runs_nothing_while_the_list_is_empty() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "zzz");

    world.press_and_let_go(named(ENTER));

    assert!(is_open(&world));
    assert_eq!(text_of_the_field(&world), "zzz");
    assert_eq!(rows(&world), [""; 0]);
    assert_eq!(changes(&world), NO_CHANGE);
}
