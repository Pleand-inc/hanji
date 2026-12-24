#![cfg(test)]

use std::time::Duration;

use hanji_protocol::purpose::Purpose;
use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::Widening;

use crate::trusted::trusted_by_the_holder_of;
use crate::window::Window;
use crate::world::{World, wait_until};

#[test]
fn a_number_from_before_a_handover_is_refused_after_it_and_changes_nothing() {
    let mut world = World::named("number-handed-over");
    let mut app = world.app();
    let person = app.sets_up();
    let before = trusted_by_the_holder_of(&world);
    let turns_on = person.widens(Widening::TurnOn, app.number());
    world.time_passes(Duration::from_secs(5));
    world.a_new_version_lies_ready();
    Window::that_begins_with(&world, Purpose::TakeOver).until_it_is_closed();
    wait_until("a new version that took over", || {
        world.text_of_the_log().contains("\"took-over\"")
    });
    assert_eq!(
        world.app().does(&turns_on),
        AnswerToAnAct::Refused(ActRefusal::NumberNotValid)
    );
    assert_eq!(trusted_by_the_holder_of(&world), before);
}
