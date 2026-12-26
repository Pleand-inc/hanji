#![cfg(test)]

use hanji_configuration::pipe::told::Told;
use hanji_protocol::terminal::{BlockedBy, State, Status, Terminal};

use super::world_with_others::{AT_WORK, WorldWithOthers};
use crate::attention::blocked_by;
use crate::holder_of_a_test::terminal;

const NOTHING: [(&str, &str); 0] = [];

fn with_two_tabs_one_of_which_calls() -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.world.report(20, blocked_by(BlockedBy::Permission));
    assert_eq!(others.world.macos.texts(), [("탭 2", "허락 필요")]);
    assert_eq!(others.world.macos.mark, 1);
    others
}

#[test]
fn the_calls_of_a_computer_end_when_the_window_changes_to_another() {
    let mut others = with_two_tabs_one_of_which_calls();
    others.attach_to(AT_WORK);
    others.steps(5);
    assert_eq!(others.world.macos.texts(), NOTHING);
    assert_eq!(others.world.macos.mark, 0);

    let at_work = &mut others.computer_mut(AT_WORK).holder;
    at_work.set_the_terminal(Terminal {
        records: vec![blocked_by(BlockedBy::Question)],
        ..terminal(20, State::Running)
    });
    others.wait_until("the call at the other computer", |others| {
        others.world.macos.mark == 1
    });
    assert_eq!(others.world.macos.texts(), [("회사 맥 2", "답변 필요")]);

    others.choose_this_computer();
    others.wait_until("this computer", |others| !others.shows(AT_WORK));
    others.steps(5);
    assert_eq!(others.world.macos.texts(), NOTHING);
    assert_eq!(others.world.macos.mark, 0);
    assert_eq!(others.world.shown_tab(), Some(1));
    let status = others.world.session.view().tabs[1].status.clone();
    assert_eq!(status.map(|held| held.status), Some(Status::Blocked));
}

#[test]
fn a_late_click_on_a_notification_of_the_computer_before_shows_no_tab_of_this_one() {
    let mut others = with_two_tabs_one_of_which_calls();
    let number = others.world.macos.notifications[0].number;
    others.attach_to(AT_WORK);
    others.world.tell(Told::TheNotificationWasClicked(number));
    assert_eq!(others.world.shown_tab(), Some(1));
}

#[test]
fn a_click_on_a_notification_closes_the_list_of_computers() {
    let mut others = with_two_tabs_one_of_which_calls();
    let number = others.world.macos.notifications[0].number;
    others.open_the_list();
    others.world.tell(Told::TheNotificationWasClicked(number));
    others.world.type_text("y");
    assert_eq!(others.world.typed(20), "y");
}
