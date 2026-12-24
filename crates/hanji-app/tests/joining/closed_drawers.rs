#![cfg(test)]

use hanji_protocol::tabs::{Tab, TabChange};
use hanji_protocol::terminal::{End, State};
use hanji_protocol::viewer::FromViewer;

use crate::pressed_keys::{ENTER, command, letter_key, named};
use crate::world::{World, tab, tabs, with_a_drawer};

const CODE_OF_L: u16 = 37;

fn opens_a_drawer(message: &FromViewer) -> bool {
    matches!(message, FromViewer::ChangeTabs(asked)
        if matches!(asked.change, TabChange::OpenDrawer { .. }))
}

#[test]
fn the_agent_gets_the_keys_after_a_drawer_closed_whose_shell_lives_on() {
    let open = with_a_drawer(tab(1));
    let mut world = World::of(vec![open.clone()]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.type_text("a");
    assert_eq!(world.typed(11), "a");
    world.press_and_let_go(command("k"));
    world.tell_the_tabs(vec![Tab {
        drawer_is_open: false,
        ..open
    }]);
    world.holder.accept_the_last();
    world.settle();
    world.press_and_let_go(letter_key(CODE_OF_L, ("l", "l")));
    assert_eq!(world.holder.typed_into(10), b"l");
    assert_eq!(world.holder.typed_into(11), b"");
}

#[test]
fn neither_an_agent_that_starts_again_nor_an_app_that_does_opens_a_drawer() {
    let mut world = World::of(tabs(1));
    let ended = State::Ended(End::Status(0));
    world.holder.set_the_state_of(10, ended);
    world.settle();
    world.press_and_let_go(named(ENTER));
    world.holder.set_the_state_of(10, State::Running);
    world.holder.accept_the_last();
    world.settle();
    world.start_the_app_again();
    assert_eq!(world.shown_tab(), Some(1));
    assert!(!world.holder.heard.iter().any(opens_a_drawer));
    assert_eq!(world.session.app.scene.terminals.len(), 1);
}
