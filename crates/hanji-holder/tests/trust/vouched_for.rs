#![cfg(test)]

use hanji_channel::AttemptEnd;
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::Widening;

use crate::device::Device;
use crate::trusted::trusted_by_the_holder_of;
use crate::visit::asks;
use crate::visited::{InAnOrganisation, Visited};

#[test]
fn a_member_whose_channel_the_relay_lets_through_is_not_let_in_and_the_list_is_as_it_was() {
    let (jisu, minho) = (
        Device::named("지수의 맥", 185),
        Device::named("민호의 맥", 186),
    );
    let mut joined = InAnOrganisation::with("vouched-for", &[&jisu, &minho]);
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(
        joined.app.widens(&joined.person, lets_in),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    let before = trusted_by_the_holder_of(&joined.world);
    assert_eq!(before.let_in.as_ref().map(Vec::len), Some(1));
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let way = (group, &joined.person.card);
    let refusal = asks(&minho, way, &mut relay).refusal();
    assert_eq!(refusal, Some(AttemptEnd::NotLetIn));
    assert_eq!(trusted_by_the_holder_of(&joined.world), before);
    asks(&jisu, way, &mut relay).opened();
}

#[test]
fn a_device_that_no_member_approved_is_refused_although_the_relay_lets_it_through() {
    let new = Device::named("새 맥", 187);
    let mut visited = Visited::by_the_personal_group_of("not-approved", &[]);
    let before = trusted_by_the_holder_of(&visited.world);
    assert_eq!(visited.is_asked_by(&new).refusal(), None);
    assert_eq!(trusted_by_the_holder_of(&visited.world), before);
}
