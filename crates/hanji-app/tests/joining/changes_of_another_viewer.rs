#![cfg(test)]

use hanji_configuration::pipe::told::Told;
use hanji_protocol::viewer::FromViewer;

use crate::pressed_keys::command;
use crate::world::{World, tab, tabs};

const NO_TAB: &str = "열린 탭이 없어요";
const NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB: u32 = 10;

fn count_of_the_changes_asked_for(world: &World) -> usize {
    let heard = world.holder.heard.iter();
    heard
        .filter(|message| matches!(message, FromViewer::ChangeTabs(_)))
        .count()
}

#[test]
fn a_viewer_without_a_tab_shows_the_new_one_whether_it_asked_or_not() {
    for asks in [true, false] {
        let mut world = World::of(tabs(1));
        world.tell_the_tabs(Vec::new());
        assert!(world.labels().contains(&NO_TAB));
        world.forget();
        if asks {
            world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB));
        }
        world.tell_the_tabs(vec![tab(2)]);
        if asks {
            world.holder.accept_the_last_with(2);
            world.settle();
        }
        assert_eq!(world.shown_tab(), Some(2));
        assert!(!world.labels().contains(&NO_TAB));
        assert_eq!(count_of_the_changes_asked_for(&world), usize::from(asks));
        world.type_text("a");
        assert_eq!(world.typed(20), "a");
    }
}

#[test]
fn a_viewer_goes_on_showing_its_tab_when_another_one_moves_before_it() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("2"));
    world.show(20, &["second"]);
    world.tell_the_tabs(vec![tab(3), tab(1), tab(2)]);
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(world.rows_shown(0)[0], "second");
}

#[test]
fn a_viewer_goes_on_showing_its_tab_when_another_one_closes() {
    let mut world = World::of(tabs(3));
    world.press_and_let_go(command("3"));
    world.tell_the_tabs(vec![tab(2), tab(3)]);
    assert_eq!(world.shown_tab(), Some(3));
}
