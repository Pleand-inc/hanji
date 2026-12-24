#![cfg(test)]

use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::{Body, Founding, GroupKind};

use crate::device::{Device, GROUP_OF_A_FOUNDING};
use crate::trusted::trusted_by_the_holder_of;
use crate::visited::Visited;
use crate::world::World;

#[test]
fn an_organisation_with_a_name_outside_the_bounds_is_refused_and_not_founded() {
    let world = World::named("nameless");
    let mut app = world.app();
    let person = app.sets_up();
    let before = trusted_by_the_holder_of(&world);
    for name in [String::new(), "가".repeat(65)] {
        let founding = Body::Found(Founding {
            kind: GroupKind::Organisation,
            name,
            founder: person.card.clone(),
        });
        assert_eq!(
            app.states(&person, (GROUP_OF_A_FOUNDING, founding)),
            AnswerToAnAct::Refused(ActRefusal::NameNotAllowed)
        );
    }
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn the_log_of_access_holds_a_name_that_disguises_itself_on_one_line() {
    let laptop = Device::named("집\n 맥\u{202E}북", 172);
    let mut visited = Visited::by_the_personal_group_of("disguised", &[&laptop]);
    visited.is_asked_by(&laptop).opened();
    for event in ["device-approved", "channel-opened"] {
        let line = visited
            .world
            .waits_for_the_access_log(event, |line| line.event == event);
        assert_eq!(line.name.as_deref(), Some("집 맥북"), "{event}");
    }
}
