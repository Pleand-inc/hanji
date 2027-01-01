#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;

use super::folders::{
    FOLDERS_ARE_OF_THIS_COMPUTER, changes_to_the_computer_at_work,
    no_computer_is_asked_for_a_change,
};
use super::look_of_the_panel::whole_panel;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::menus_of_commands::last_panel;
use crate::pressed_keys::{ESCAPE, TAB, named};
use crate::settings::moving::{line_of_the_keys, reached_in};
use crate::settings::sample::covers_the_sample_with_everything_in;
use crate::settings::shown::{
    HEIGHT_WITH_ROOM_FOR_EVERY_ROW, are_open, open_in, press_the_key_of_the_settings, shown_in,
};
use crate::world::World;

const THE_CONFIGURATION_IS_HERE: &str =
    "설정은 이 컴퓨터에 있어요. 이 컴퓨터를 고르고 다시 시도해 주세요";
const FOLDER: &str = "시작 폴더";

fn with_room_for_every_row() -> WorldWithOthers {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    others
        .world
        .change_the_window(|window| window.size.height = HEIGHT_WITH_ROOM_FOR_EVERY_ROW);
    others.world.forget();
    others
}

fn opened_at_work() -> WorldWithOthers {
    let mut others = with_room_for_every_row();
    changes_to_the_computer_at_work(&mut others);
    press_the_key_of_the_settings(&mut others.world);
    assert!(are_open(&others.world));
    others
}

#[test]
fn the_settings_close_when_the_window_changes_to_another_computer() {
    let mut others = with_room_for_every_row();
    press_the_key_of_the_settings(&mut others.world);
    assert!(are_open(&others.world));
    changes_to_the_computer_at_work(&mut others);
    assert!(!are_open(&others.world));
}

#[test]
fn the_panel_for_other_computers_stands_over_the_sample() {
    let mut others = with_room_for_every_row();
    press_the_key_of_the_settings(&mut others.world);
    others.open_the_list();
    let panel = whole_panel(&others);
    assert!(covers_the_sample_with_everything_in(&others.world, panel));
}

#[test]
fn the_line_of_the_keys_is_gone_while_the_panel_for_other_computers_is_open() {
    let mut others = with_room_for_every_row();
    press_the_key_of_the_settings(&mut others.world);
    others.world.press_and_let_go(named(TAB));
    let reached = reached_in(&others.world).map(str::to_owned);
    assert!(reached.is_some());

    others.open_the_list();
    assert_eq!(line_of_the_keys(&others.world), None);
    others.world.press_and_let_go(named(ESCAPE));
    assert_eq!(reached_in(&others.world), reached.as_deref());
}

#[test]
fn the_row_of_the_folder_opens_no_panel_while_another_computer_is_shown() {
    let mut others = opened_at_work();
    open_in(&mut others.world, FOLDER);
    others.wait_for_the_notice(FOLDERS_ARE_OF_THIS_COMPUTER);
    assert_eq!(last_panel(&others.world), None);
    assert_eq!(
        shown_in(&others.world, FOLDER),
        ["새 탭이 여기에서 열려요", "~/", "›"]
    );
}

#[test]
fn the_row_of_the_file_names_the_first_file_while_another_computer_is_shown() {
    let others = opened_at_work();
    assert_eq!(
        shown_in(&others.world, "설정 파일"),
        [
            "Lisp로 직접 바꿔요. 저장하면 바로 적용돼요",
            "init.scm",
            "›"
        ]
    );
}

#[test]
fn no_agent_for_the_settings_opens_while_another_computer_is_shown() {
    let ways: [fn(&mut World); 2] = [
        |world| open_in(world, "Claude에게 맡기기"),
        |world| {
            let item = MenuItem::AskAnAgentForTheSettings.number();
            world.tell(Told::Chosen(item));
        },
    ];
    for ask in ways {
        let mut others = opened_at_work();
        ask(&mut others.world);
        others.wait_for_the_notice(THE_CONFIGURATION_IS_HERE);
        no_computer_is_asked_for_a_change(&mut others);
    }
}
