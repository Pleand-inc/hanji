#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_protocol::terminal::{BlockedBy, State, Status};

use super::opened::{SHELL, hide, shown};
use crate::attention::{blocked_by, that_is};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::{World, tabs};

fn calls_for_the_person(world: &World) -> bool {
    world.orders.iter().any(|order| {
        matches!(
            order,
            Order::GiveTheNotification(_) | Order::MarkTheIcon(1..) | Order::Announce(_)
        )
    })
}

#[test]
fn an_agent_that_waits_in_the_quick_terminal_calls_for_nobody() {
    let mut world = shown();
    world.report(SHELL, that_is(Status::Working));
    hide(&mut world);
    world.forget();

    world.report(SHELL, blocked_by(BlockedBy::Permission));

    assert!(!calls_for_the_person(&world));
}

#[test]
fn an_agent_of_a_tab_calls_for_nobody_from_the_quick_terminal() {
    let mut world = shown();
    world.tell_the_tabs(tabs(2));
    world.report(20, that_is(Status::Working));
    hide(&mut world);
    world.forget();

    world.report(20, blocked_by(BlockedBy::Permission));

    assert!(!calls_for_the_person(&world));
}

#[test]
fn the_tabs_of_the_holder_change_nothing_in_the_quick_terminal() {
    let mut world = shown();
    world.show(SHELL, &["kept"]);

    world.tell_the_tabs(tabs(2));

    assert_eq!(world.shown_tab(), None);
    assert_eq!(world.session.app.scene.terminals.len(), 1);
    assert_eq!(world.rows_shown(0)[0], "kept");
    assert_eq!(world.labels(), [""; 0]);
}

#[test]
fn a_quick_shell_is_no_tab_of_the_main_window() {
    let mut holder = HolderOfATest::with(tabs(2));
    holder.set_the_state_of(SHELL, State::Running);
    let mut world = World::as_shipped(holder);
    let before = world.labels().len();

    world.report(SHELL, blocked_by(BlockedBy::Permission));

    assert_eq!(world.labels().len(), before);
    assert!(!calls_for_the_person(&world));
}
