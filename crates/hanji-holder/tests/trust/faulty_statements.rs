#![cfg(test)]

use hanji_channel::Envelope;
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{
    ActNumber, BYTES_OF_A_SIGNATURE, Body, Draft, GroupId, GroupKind, MOST_BYTES_OF_A_STATEMENT,
    Statement, UnknownKind, Widening,
};

use crate::device::{Device, Person, approve, sign};
use crate::kept_channel::{are_attached_now, is_answered};
use crate::trusted::trusted_by_the_holder_of;
use crate::visit::asks;
use crate::visited::InAnOrganisation;
use crate::world::seconds;

const NUMBER_OF_ANOTHER_HOLDER: ActNumber = ActNumber::from_bytes([9; 16]);
const SECONDS_OF_AN_HOUR: u64 = 3_600;

fn with_its_length(statement: &[u8]) -> Vec<u8> {
    let length = u16::try_from(statement.len()).unwrap();
    [length.to_be_bytes().as_slice(), statement].concat()
}

fn draft_by(signer: &Person, (group, body): (GroupId, Body)) -> Draft {
    Draft {
        group,
        signer: signer.id(),
        signed_at: seconds(),
        number: NUMBER_OF_ANOTHER_HOLDER,
        body,
    }
}

fn of_a_later_version(bytes: usize) -> Body {
    Body::Unknown(UnknownKind {
        kind: 99,
        may_go_on_without_it: true,
        content: vec![7; bytes],
    })
}

fn longer_than_the_bound(administrator: &Device, group: GroupId) -> Vec<u8> {
    let short = draft_by(&administrator.person, (group, of_a_later_version(1)));
    let signed = short.signed_with(&administrator.proves(b"")).unwrap();
    let before_the_statement =
        short.text().unwrap().len() - (signed.to_bytes().len() - BYTES_OF_A_SIGNATURE);
    let body = of_a_later_version(MOST_BYTES_OF_A_STATEMENT);
    let text = draft_by(&administrator.person, (group, body))
        .text()
        .unwrap();
    let signature = sign(&administrator.person.approval, &text);
    let statement = [&text[before_the_statement..], signature.bytes()].concat();
    assert!(statement.len() > MOST_BYTES_OF_A_STATEMENT);
    statement
}

fn with_a_changed_byte(statement: &Statement) -> Vec<u8> {
    let mut bytes = statement.to_bytes();
    *bytes.last_mut().unwrap() ^= 1;
    bytes
}

fn signed_by_the_device_key(administrator: &Device, (group, body): (GroupId, Body)) -> Vec<u8> {
    let draft = draft_by(&administrator.person, (group, body));
    let signature = administrator.proves(&draft.text().unwrap());
    draft.signed_with(&signature).unwrap().to_bytes()
}

#[test]
fn a_statement_that_fails_a_check_changes_no_record_and_no_open_channel() {
    let (member, outsider, new) = (
        Device::named("지수의 맥", 176),
        Device::named("낯선 맥", 177),
        Device::named("새 맥", 178),
    );
    let mut joined = InAnOrganisation::with("faulty", &[&member]);
    let lets_in = Widening::LetIn(member.id());
    assert_eq!(
        joined.app.widens(&joined.person, lets_in),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let mut visit = asks(&member, (group, &joined.person.card), &mut relay).opened();
    visit.is_greeted(&mut relay);
    let before = trusted_by_the_holder_of(&joined.world);

    let administrator = &joined.administrator;
    let approval = || (approve(new.card()), seconds());
    let of_another_group = administrator
        .founds(GroupKind::Organisation, seconds() - SECONDS_OF_AN_HOUR)
        .group();
    assert_ne!(of_another_group, group);
    let faulty = [
        with_a_changed_byte(&administrator.states_elsewhere(group, approval())),
        administrator
            .states_elsewhere(of_another_group, approval())
            .to_bytes(),
        outsider.states_elsewhere(group, approval()).to_bytes(),
        signed_by_the_device_key(administrator, (group, approve(new.card()))),
        member.states_elsewhere(group, approval()).to_bytes(),
        longer_than_the_bound(administrator, group),
    ];
    for statement in &faulty {
        relay.says(&Envelope::Statements(with_its_length(statement)));
        is_answered(&mut visit, &mut relay);
        are_attached_now(&mut joined.app, &[&member]);
        assert_eq!(trusted_by_the_holder_of(&joined.world), before);
    }

    relay.gives(&[administrator.states_elsewhere(group, approval())]);
    joined
        .app
        .waits_for_the_record(GroupKind::Organisation, |record| {
            record.card_of(new.id()).is_some()
        });
}
