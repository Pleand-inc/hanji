#![cfg(test)]

use std::collections::BTreeSet;

use hanji_trust::{Body, DeviceId, GroupKind, Record};

use super::clocks_of_a_test::seconds;
use super::device::{Device, GROUP_OF_A_FOUNDING, approve};
use super::trusting::{OF_A_COLLEAGUE, last_body, number};
use super::world_with_others::WorldWithOthers;

const SECONDS_IN_A_DAY: u64 = 86_400;
const DAYS_OF_A_PLACE: u64 = 90;
const PLACE_HAS_ENDED: &str = "플랜드에서 이 컴퓨터의 자리가 끝났어요. 관리자가 연장할 수 있어요";
const THREE_PLACES_END_SOON: &str = "30일 안에 자리가 끝나는 기기가 3대 있어요";
const NAME_OF_THE_ORGANISATION: &str = "플랜드";

const fn days(count: u64) -> u64 {
    count * SECONDS_IN_A_DAY
}

fn has_a_place_of_a_colleague(others: &mut WorldWithOthers, approved_at: u64) {
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let mut record = colleague.founds(GroupKind::Organisation, approved_at - 1);
    let approval = (approve(&others.trust.own.card), approved_at);
    record.take(vec![colleague.states_elsewhere(record.group(), approval)]);
    others.trust.organisation = Some(record);
    others.trust.tell_everything();
    others.steps(2);
}

#[test]
fn a_place_that_nobody_renewed_for_ninety_days_has_ended_and_is_told_so() {
    let mut others = WorldWithOthers::of(&[]);
    for (days_ago, has_ended) in [(DAYS_OF_A_PLACE - 1, false), (DAYS_OF_A_PLACE, true)] {
        has_a_place_of_a_colleague(&mut others, seconds() - days(days_ago));
        others.open_the_list();
        assert_eq!(others.panel_shows(PLACE_HAS_ENDED), has_ended);
        assert_eq!(others.panel_shows(NAME_OF_THE_ORGANISATION), !has_ended);
        assert_eq!(others.panel_shows(OF_A_COLLEAGUE), !has_ended);
    }
}

pub(super) fn administers_places_approved(
    others: &mut WorldWithOthers,
    days_ago: &[u64],
) -> Vec<Device> {
    let own = others.trust.own.clone();
    let founding = (GROUP_OF_A_FOUNDING, own.founding(GroupKind::Organisation));
    let founded_at = seconds() - days(DAYS_OF_A_PLACE - 1);
    let mut record = Record::founded_by(own.states(founding, (founded_at, number(200)))).unwrap();
    let members: Vec<Device> = (90..)
        .zip(days_ago)
        .map(|(key, days_ago)| Device::named(&format!("{days_ago}일 전의 맥"), key))
        .collect();
    let approvals = (201..)
        .zip(members.iter().zip(days_ago))
        .map(|(count, (member, days_ago))| {
            let approval = (record.group(), approve(member.card()));
            own.states(approval, (seconds() - days(*days_ago), number(count)))
        })
        .collect();
    record.take(approvals);
    others.trust.organisation = Some(record);
    others.trust.tell_everything();
    others.steps(2);
    members
}

fn holds_in_days(others: &WorldWithOthers, (device, count): (DeviceId, u64)) -> bool {
    let record = others.trust.organisation.as_ref().unwrap();
    record.admits(device, seconds() + days(count))
}

#[test]
fn an_administrator_renews_every_place_that_ends_soon_with_one_question() {
    let mut others = WorldWithOthers::of(&[]);
    let members = administers_places_approved(&mut others, &[61, 70, 80, 10]);
    let (end_soon, holds_long) = members.split_at(3);
    others.open_the_list();
    assert!(others.panel_shows(THREE_PLACES_END_SOON));
    others.press("연장");
    others.act_until_done();

    let Body::Renew(renewed) = last_body(&others) else {
        panic!("{:?} renews nothing", last_body(&others));
    };
    let expected: BTreeSet<DeviceId> = end_soon.iter().map(Device::id).collect();
    assert_eq!(renewed.iter().copied().collect::<BTreeSet<_>>(), expected);
    let named: Vec<String> = renewed
        .iter()
        .filter_map(|device| end_soon.iter().find(|member| member.id() == *device))
        .map(|member| {
            let card = member.card();
            format!("{} ({})", card.name(), card.keys().digits())
        })
        .collect();
    let question = format!("연장: {}", named.join(", "));
    assert_eq!(others.enclave.questions(), [question]);

    for member in end_soon {
        assert!(holds_in_days(&others, (member.id(), DAYS_OF_A_PLACE - 1)));
        assert!(!holds_in_days(&others, (member.id(), DAYS_OF_A_PLACE)));
    }
    assert!(!holds_in_days(
        &others,
        (holds_long[0].id(), DAYS_OF_A_PLACE - 1)
    ));
    assert!(!others.panel_shows("연장"));
    assert!(!others.panel_shows(THREE_PLACES_END_SOON));
}
