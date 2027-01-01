#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;

use super::shown::{reads_the_files_again, stands, started_with, that_asks};
use crate::failed_starts::folders_of_the_openings;
use crate::folders::is_accepted;
use crate::pressed_keys::command;
use crate::settings::shown::{press_the_key_of_the_settings, write_a_file};
use crate::world::{CHOSEN_FOLDER, World, tabs};

const WITHOUT_ITS_END: &str = "(set-options! :font-size 15";
const WITH_ITS_END: &str = "(set-options! :font-size 15)";

fn is_asked_at_the_next_start(world: &mut World) {
    world.start_the_app_again();
    assert!(stands(world));
}

#[test]
fn a_choice_that_is_taken_out_of_the_files_brings_the_question_at_the_next_start_alone() {
    let mut world = started_with(tabs(1), &[("settings.scm", CHOSEN_FOLDER)]);
    world.take_the_chosen_folder_away();
    reads_the_files_again(&mut world);
    assert!(!stands(&world));
    assert_eq!(world.shown_tab(), Some(1));
    is_asked_at_the_next_start(&mut world);
}

#[test]
fn a_tab_that_is_opened_in_another_way_is_shown_in_the_place_of_the_question() {
    let asks_an_agent: fn(&mut World) = |world| {
        let item = MenuItem::AskAnAgentForTheSettings.number();
        world.tell(Told::Chosen(item));
    };
    let from_the_settings: fn(&mut World) = |world| {
        press_the_key_of_the_settings(world);
        world.press_and_let_go(command("t"));
    };
    for (opens, folder) in [
        (asks_an_agent, "~/.config/hanji"),
        (from_the_settings, "~/"),
    ] {
        let mut world = that_asks(0);
        opens(&mut world);
        assert_eq!(folders_of_the_openings(&world), [folder]);
        is_accepted(&mut world);
        assert!(!stands(&world), "{folder}");
        assert_eq!(world.shown_tab(), Some(1), "{folder}");
        is_asked_at_the_next_start(&mut world);
    }
}

#[test]
fn a_file_that_fails_at_the_start_puts_the_question_off_to_the_next_start() {
    let mut world = started_with(Vec::new(), &[("init.scm", WITHOUT_ITS_END)]);
    assert!(!stands(&world));
    assert_eq!(folders_of_the_openings(&world), ["~/"]);
    is_accepted(&mut world);

    write_a_file(&world, ("init.scm", WITH_ITS_END));
    reads_the_files_again(&mut world);
    assert!(!stands(&world));
    assert_eq!(world.shown_tab(), Some(1));
    is_asked_at_the_next_start(&mut world);
}

#[test]
fn a_file_that_fails_under_the_question_is_told_over_it() {
    let mut world = that_asks(0);
    write_a_file(&world, ("init.scm", WITHOUT_ITS_END));
    reads_the_files_again(&mut world);
    let notice = world.notice().unwrap();
    assert!(notice.contains("init.scm"), "{notice}");
    assert!(stands(&world));
}
