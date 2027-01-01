#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::closing::Reason;

use super::shown::{stands, that_asks, without_a_chosen_folder};
use crate::attaching::{NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN, told_reason};
use crate::failed_starts::folders_of_the_openings;
use crate::folders::is_accepted;
use crate::menus_of_commands::{choose, end_the_panel};
use crate::pressed_keys::{ESCAPE, command, named};
use crate::quick_terminal::opened::{SHELL, WHOLE_ROOM, holder_that_starts_the_shell, show};
use crate::settings::shown::{are_open, press_in, press_the_key_of_the_settings, shown_in};
use crate::world::World;

const HEIGHT_WITH_ROOM_FOR_EVERY_ROW: f32 = 1_000.0;
const FOLDER: &str = "새 탭의 폴더";
const FONTS: &str = "글꼴";
const CHOOSE: &str = "고르기";
const MILLISECONDS_UNTIL_THE_NEXT_TRY: u64 = 1_000;

fn with_open_settings(count_of_the_tabs: u64) -> World {
    let mut world = that_asks(count_of_the_tabs);
    world.change_the_window(|window| window.size.height = HEIGHT_WITH_ROOM_FOR_EVERY_ROW);
    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));
    world
}

fn choose_or_leave_the_default_configuration(world: &mut World) {
    let item = MenuItem::UseTheDefaultConfiguration.number();
    world.tell(Told::Chosen(item));
}

#[test]
fn the_quick_terminal_shows_its_shell_without_a_question() {
    let mut world = without_a_chosen_folder(holder_that_starts_the_shell(), &[]);
    world.start_the_app_of_the_quick_terminal();
    world.window.size = WHOLE_ROOM;
    world.window.is_visible = false;
    world.begin_the_holder();
    world.show_the_window();
    show(&mut world);
    world.show(SHELL, &["$"]);
    assert_eq!(world.labels(), [""; 0]);
    assert_eq!(world.rows_shown(0)[0], "$");
}

#[test]
fn the_default_configuration_shows_no_question_until_it_is_taken_away() {
    let mut world = that_asks(0);
    choose_or_leave_the_default_configuration(&mut world);
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/"]);
    is_accepted(&mut world);
    choose_or_leave_the_default_configuration(&mut world);
    assert!(stands(&world));
}

#[test]
fn a_tab_that_the_person_opened_under_the_default_configuration_ends_the_question() {
    let mut world = that_asks(1);
    choose_or_leave_the_default_configuration(&mut world);
    world.press_and_let_go(command("t"));
    is_accepted(&mut world);
    choose_or_leave_the_default_configuration(&mut world);
    assert!(!stands(&world));
    assert_eq!(world.shown_tab(), Some(2));
}

#[test]
fn the_question_comes_back_after_the_settings_when_no_folder_was_chosen_there() {
    let mut world = with_open_settings(1);
    assert!(!stands(&world));
    assert!(world.labels().contains(&"탭 1"));
    press_in(&mut world, FONTS, CHOOSE);
    let families = ["Menlo", "Monaco"].map(str::to_owned);
    world.tell(Told::TheFontsOfOneWidth(families.into()));
    choose(&mut world, "Monaco");
    assert_eq!(shown_in(&world, FONTS), ["Monaco", CHOOSE]);
    world.press_and_let_go(named(ESCAPE));
    assert!(stands(&world));
}

#[test]
fn a_folder_that_is_chosen_in_the_settings_answers_the_question() {
    let mut world = with_open_settings(0);
    press_in(&mut world, FOLDER, CHOOSE);
    let work = world.folder.join("work");
    end_the_panel(&mut world, work.to_str());
    world.press_and_let_go(named(ESCAPE));
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/work"]);
}

#[test]
fn a_reason_for_having_no_holder_goes_before_the_question() {
    let mut world = that_asks(1);
    world.end_the_holder();
    world.holder.turns_away_with = Some(Reason::TooManyViewers);
    world.begin_the_holder();
    for _ in 0..2 {
        world.wait(MILLISECONDS_UNTIL_THE_NEXT_TRY);
    }
    assert!(told_reason(&world).is_some());
    assert!(!stands(&world));

    world.holder.turns_away_with = None;
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    world.wait(MILLISECONDS_UNTIL_THE_NEXT_TRY);
    assert!(stands(&world));
}
