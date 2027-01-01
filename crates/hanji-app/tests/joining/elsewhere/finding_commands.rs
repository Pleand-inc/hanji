#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::told::Told;

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::finding_commands::palette::{is_open, press_the_key_of_the_palette};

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
