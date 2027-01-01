#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;

use super::same_numbers::changes_in;
use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::finding_commands::palette::{
    answer, is_open, press_the_key_of_the_palette, runs, text_of_the_field,
};
use crate::pressed_keys::{ENTER, named};
use crate::typing::changes;

const INPUT_WAS_DROPPED: &str =
    "연결이 끊긴 동안 입력한 내용은 전달되지 않았어요. 화면을 확인하고 다시 입력해 주세요";

fn is_lost(others: &WorldWithOthers) -> bool {
    others.world.session.app.scene.terminals[0].is_lost
}

#[test]
fn the_panel_of_the_computers_closes_the_palette_and_lets_none_open() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    press_the_key_of_the_palette(&mut others.world);
    assert!(is_open(&others.world));

    others.open_the_list();
    assert!(!is_open(&others.world));
    let item = Told::Chosen(MenuItem::FindACommand.number());
    others.world.tell(item);

    assert!(!is_open(&others.world));
    assert!(others.panel_shows(AT_WORK));
    assert_eq!(others.world.notice(), None);
}

#[test]
fn an_expression_that_waits_ends_with_a_notice_when_another_computer_is_shown() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    others.puts_a_screen(AT_WORK, (10, &[AT_WORK]));
    others.choose(AT_WORK);
    press_the_key_of_the_palette(&mut others.world);
    runs(&mut others.world, "(open-tab)");
    assert_eq!(changes(&others.world).len(), 1);

    others.wait_until("the other computer", |others| others.shows(AT_WORK));

    let stopped = "창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: (open-tab)";
    assert_eq!(others.world.notice(), Some(stopped));
    assert_eq!(text_of_the_field(&others.world), "(open-tab)");
    assert_eq!(answer(&others.world), [""; 0]);
    others.world.press_and_let_go(named(ENTER));
    others.wait_until("a request at the other computer", |others| {
        changes_in(&others.computer(AT_WORK).holder.heard).len() == 1
    });
}

#[test]
fn the_question_about_dropped_input_closes_the_palette() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    others.attach_to(AT_WORK);
    others.relay.is_away = true;
    others.cut_every_connection();
    others.wait_until("the cut", is_lost);
    others.world.type_text("a");
    press_the_key_of_the_palette(&mut others.world);
    assert!(is_open(&others.world));

    others.relay.is_away = false;
    others.wait_until("the question", |others| {
        others.world.labels().contains(&INPUT_WAS_DROPPED)
    });

    assert!(!is_open(&others.world));
}
