#![cfg(test)]

use hanji_protocol::closing::Reason;
use hanji_protocol::fault::Fault;
use hanji_protocol::first::{FirstFault, FirstMessage};
use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::parts::MOST_BYTES_OF_A_PART;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::{
    ActNumber, ActRefusal, AnswerToAnAct, AnswerToSettingUp, ChangeOfTheComputer, DeviceIdentity,
    FromApp, GroupKind, LogOfAccess, OpenRemoval, OpenRemovals, OwnKeys, Pairing, PairingResult,
    RecordOfAGroup, RelayOfAGroup, SetUp, StandingOfARelay, StatementIdentity, StatementsOfAMember,
    ToApp, TrustOnDisk,
};
use hanji_protocol::viewer::FromViewer;

use crate::samples::{message, without_its_length};

const DEVICE: DeviceIdentity = DeviceIdentity(*b"dddddddddddddddddddddddddddddddd");
const MEMBER: DeviceIdentity = DeviceIdentity(*b"mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm");
const STATEMENT: StatementIdentity = StatementIdentity(*b"ssssssssssssssssssssssssssssssss");

fn has_its_bytes_and_is_read_from_them(sent: &ToApp, kind: u8, body: &[u8]) {
    let bytes = message(kind, body);
    assert_eq!(sent.to_bytes().unwrap(), bytes, "{sent:?}");
    assert_eq!(ToApp::read(without_its_length(&bytes)).as_ref(), Ok(sent));
}

fn ended(result: PairingResult) -> FromApp {
    FromApp::Pairing(Pairing::Ended {
        device: None,
        result,
    })
}

fn what_the_app_sends() -> Vec<(FromApp, u8, Vec<u8>)> {
    let with_a_device = FromApp::Pairing(Pairing::Ended {
        device: Some(DEVICE),
        result: PairingResult::Joined,
    });
    let set_up = |gives_up_its_groups| {
        FromApp::SetUp(SetUp {
            gives_up_its_groups,
        })
    };
    let statements = FromApp::StatementsOfAMember(StatementsOfAMember {
        member: MEMBER,
        statements: b"abc".to_vec(),
    });
    let changed = FromApp::ChangeOfTheComputer;
    vec![
        (FromApp::ConnectAgain, 70, Vec::new()),
        (changed(ChangeOfTheComputer::TheNetworkChanged), 71, vec![0]),
        (changed(ChangeOfTheComputer::ItWoke), 71, vec![1]),
        (FromApp::Relay(None), 72, vec![0]),
        (
            FromApp::Relay(RelayHost::named_by("relay.example.org")),
            72,
            b"\x01\x11relay.example.org".to_vec(),
        ),
        (set_up(false), 68, vec![0]),
        (set_up(true), 68, vec![1]),
        (statements, 69, [&MEMBER.0[..], b"\x03abc"].concat()),
        (FromApp::RequestForANumber, 65, Vec::new()),
        (FromApp::Act(vec![5]), 66, vec![5]),
        (FromApp::Pairing(Pairing::Started), 67, vec![0]),
        (
            with_a_device,
            67,
            [b"\x01\x01", &DEVICE.0[..], b"\x00"].concat(),
        ),
        (ended(PairingResult::CodeDidNotMatch), 67, vec![1, 0, 1]),
        (ended(PairingResult::CodeExpired), 67, vec![1, 0, 2]),
        (ended(PairingResult::KeysNotProven), 67, vec![1, 0, 3]),
        (ended(PairingResult::NameNotAllowed), 67, vec![1, 0, 4]),
        (ended(PairingResult::NotApproved), 67, vec![1, 0, 5]),
        (ended(PairingResult::RecordNotValid), 67, vec![1, 0, 6]),
        (ended(PairingResult::PairingBroken), 67, vec![1, 0, 7]),
        (ended(PairingResult::OtherEndLeft), 67, vec![1, 0, 8]),
        (ended(PairingResult::Cancelled), 67, vec![1, 0, 9]),
    ]
}

#[test]
fn each_message_of_the_app_has_its_bytes_and_is_read_from_them() {
    for (sent, kind, body) in what_the_app_sends() {
        let bytes = message(kind, &body);
        assert_eq!(sent.to_bytes().unwrap(), bytes, "{sent:?}");
        assert_eq!(FromApp::read(without_its_length(&bytes)), Ok(sent));
    }
}

#[test]
fn a_viewer_that_sends_what_the_other_socket_takes_is_malformed() {
    for (_, kind, body) in what_the_app_sends() {
        let bytes = message(kind, &body);
        let fault = FromViewer::read(without_its_length(&bytes), Purpose::Attach).unwrap_err();
        assert_eq!(fault, Fault::UnknownKind(kind));
        assert_eq!(fault.reason(), Reason::MessageMalformed);
    }
}

#[test]
fn a_connection_that_begins_with_what_the_other_socket_takes_does_not_name_hanji() {
    for (sent, kind, body) in what_the_app_sends() {
        assert_eq!(
            FirstMessage::at_the_start(&message(kind, &body)),
            Err(FirstFault::NotHanji),
            "{sent:?}"
        );
    }
}

#[test]
fn a_faulty_message_of_the_app_is_told_as_a_fault() {
    assert_eq!(
        message_at_the_start(&u32::MAX.to_le_bytes()),
        Err(Fault::Size(u32::MAX))
    );
    assert_eq!(FromApp::read(&[65, 0]), Err(Fault::LeftOver(1)));
    assert_eq!(FromApp::read(&[67, 0, 0]), Err(Fault::LeftOver(1)));
    assert_eq!(FromApp::read(&[70, 0]), Err(Fault::LeftOver(1)));
    assert!(matches!(FromApp::read(&[67, 1]), Err(Fault::Body(_))));
    assert_eq!(FromApp::read(&[7]), Err(Fault::UnknownKind(7)));
}

#[test]
fn a_relay_whose_name_is_no_host_is_malformed() {
    for name in ["other.example.org/group", ""] {
        let length = u8::try_from(name.len()).unwrap();
        let message = [&[72, 1, length], name.as_bytes()].concat();
        let fault = FromApp::read(&message).unwrap_err();
        assert_eq!(fault.reason(), Reason::MessageMalformed, "{name}");
    }
}

#[test]
fn a_number_and_the_answer_to_an_act_have_their_bytes() {
    let number = ToApp::NumberForAnAct(ActNumber(*b"ABCDEFGHIJKLMNOP"));
    has_its_bytes_and_is_read_from_them(&number, 97, b"ABCDEFGHIJKLMNOP");
    for (answer, body) in [
        (AnswerToAnAct::Accepted, b"\x00"),
        (AnswerToAnAct::AcceptedAndNotSaved, b"\x01"),
    ] {
        has_its_bytes_and_is_read_from_them(&ToApp::AnswerToAnAct(answer), 98, body);
    }
}

#[test]
fn an_act_is_refused_with_its_reason() {
    for (refusal, byte, name) in [
        (ActRefusal::NotSigned, 0, "not signed"),
        (ActRefusal::NumberNotValid, 1, "number not valid"),
        (ActRefusal::NotAllowedToSign, 2, "not allowed to sign"),
        (ActRefusal::NotAMember, 3, "not a member"),
        (ActRefusal::RecordNotValid, 4, "record not valid"),
        (ActRefusal::AlreadyInAGroup, 5, "already in a group"),
        (ActRefusal::DeviceWasRemoved, 6, "device was removed"),
        (ActRefusal::NameNotAllowed, 7, "name not allowed"),
        (ActRefusal::GroupIsFull, 8, "group is full"),
        (ActRefusal::RecordIsFull, 9, "record is full"),
        (ActRefusal::NotSaved, 10, "not saved"),
    ] {
        assert_eq!(refusal.to_string(), name);
        let answer = ToApp::AnswerToAnAct(AnswerToAnAct::Refused(refusal));
        has_its_bytes_and_is_read_from_them(&answer, 98, &[2, byte]);
    }
}

#[test]
fn what_the_app_is_told_of_trust_and_of_channels_has_its_bytes() {
    let removal = OpenRemoval {
        statement: STATEMENT,
        removed: DEVICE,
        is_at_the_relay: true,
        members_that_did_not_tell: vec![MEMBER],
    };
    let removals = OpenRemovals {
        removals: vec![removal],
        more_follows: false,
    };
    let bytes_of_the_removals = [
        b"\x01",
        &STATEMENT.0[..],
        &DEVICE.0,
        b"\x01\x01",
        &MEMBER.0,
        b"\x00",
    ]
    .concat();
    let one_device = [b"\x01", &DEVICE.0[..]].concat();
    for (told, kind, body) in [
        (ToApp::LetIn(vec![DEVICE]), 100, one_device.as_slice()),
        (ToApp::IsOpenToOthers(false), 101, b"\x00"),
        (ToApp::IsOpenToOthers(true), 101, b"\x01"),
        (ToApp::Attached(vec![DEVICE]), 102, &one_device),
        (ToApp::OpenRemovals(removals), 103, &bytes_of_the_removals),
        (ToApp::TrustOnDisk(TrustOnDisk::Saved), 104, b"\x00"),
        (ToApp::TrustOnDisk(TrustOnDisk::NotSaved), 104, b"\x01"),
        (ToApp::LogOfAccess(LogOfAccess::Written), 105, b"\x00"),
        (
            ToApp::LogOfAccess(LogOfAccess::LinesAreDropped),
            105,
            b"\x01",
        ),
    ] {
        has_its_bytes_and_is_read_from_them(&told, kind, body);
    }
}

#[test]
fn what_the_app_is_told_of_the_keys_and_of_the_relay_has_its_bytes() {
    for (keys, body) in [
        (OwnKeys::NotMade, &b"\x00"[..]),
        (OwnKeys::Made(b"abc".to_vec()), b"\x01\x03abc"),
        (OwnKeys::OfAnotherComputer, b"\x02"),
    ] {
        has_its_bytes_and_is_read_from_them(&ToApp::OwnKeys(keys), 106, body);
    }
    for (answer, byte) in [
        (AnswerToSettingUp::Done, 0),
        (AnswerToSettingUp::WouldLeaveItsGroups, 1),
        (AnswerToSettingUp::NoSecureEnclave, 2),
        (AnswerToSettingUp::NotMade, 3),
    ] {
        has_its_bytes_and_is_read_from_them(&ToApp::AnswerToSettingUp(answer), 107, &[byte]);
    }
    for (standing, body) in [
        (StandingOfARelay::NotWanted, &b"\x00\x00"[..]),
        (StandingOfARelay::Connecting, b"\x00\x01"),
        (StandingOfARelay::Connected, b"\x00\x02"),
        (StandingOfARelay::NotReached, b"\x00\x03"),
        (StandingOfARelay::NotVerified, b"\x00\x04"),
        (StandingOfARelay::NotAsExpected, b"\x00\x05"),
        (
            StandingOfARelay::Refused("no".to_owned()),
            b"\x00\x06\x02no",
        ),
        (StandingOfARelay::Replaced, b"\x00\x07"),
        (StandingOfARelay::Cut, b"\x00\x08"),
    ] {
        let relay = ToApp::RelayOfAGroup(RelayOfAGroup {
            group: GroupKind::Personal,
            standing,
        });
        has_its_bytes_and_is_read_from_them(&relay, 108, body);
    }
}

#[test]
fn a_record_of_a_group_has_its_bytes() {
    for (group, byte) in [(GroupKind::Personal, 0), (GroupKind::Organization, 1)] {
        let record = ToApp::RecordOfAGroup(RecordOfAGroup {
            group,
            part: b"abc".to_vec(),
            more_follows: true,
        });
        has_its_bytes_and_is_read_from_them(&record, 99, &[&[byte][..], b"\x03abc\x01"].concat());
    }
}

#[test]
fn a_long_record_goes_in_parts() {
    for (bytes, parts) in [
        (0, vec![0]),
        (MOST_BYTES_OF_A_PART, vec![MOST_BYTES_OF_A_PART]),
        (MOST_BYTES_OF_A_PART + 1, vec![MOST_BYTES_OF_A_PART, 1]),
    ] {
        let record = vec![b'x'; bytes];
        let sent = RecordOfAGroup::in_parts(GroupKind::Personal, &record);
        let lengths = sent.iter().map(|one| one.part.len()).collect::<Vec<_>>();
        assert_eq!(lengths, parts);
        let (last, before) = sent.split_last().unwrap();
        assert!(!last.more_follows);
        assert!(before.iter().all(|one| one.more_follows));
    }
}

#[test]
fn many_removals_go_in_parts() {
    let removal = OpenRemoval {
        statement: STATEMENT,
        removed: DEVICE,
        is_at_the_relay: false,
        members_that_did_not_tell: vec![MEMBER; 64],
    };
    let removals = vec![removal; 100];
    let parts = OpenRemovals::in_parts(removals.clone()).unwrap();
    assert!(parts.len() >= 4);
    let (last, before) = parts.split_last().unwrap();
    assert!(!last.more_follows);
    assert!(before.iter().all(|one| one.more_follows));
    let sent = parts.iter().flat_map(|one| one.removals.clone());
    assert_eq!(sent.collect::<Vec<_>>(), removals);
}
