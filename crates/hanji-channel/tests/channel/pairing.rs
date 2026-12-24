#![cfg(test)]

use crate::world::{Device, LATER, sign};
use hanji_channel::{
    Approving, ApprovingEvent, Code, CodeOutcome, Failure, Introduction, Invitation, Joining,
    JoiningEvent, PairingEnd,
};
use hanji_trust::Record;
use std::collections::VecDeque;

pub const FIVE_MINUTES: u64 = 300_000;

pub struct Pairing {
    pub member: Device,
    pub new: Device,
    pub record: Record,
    pub approving: Approving,
    pub joining: Joining,
    pub to_the_approving: VecDeque<Vec<u8>>,
    pub to_the_joining: VecDeque<Vec<u8>>,
    pub passed: Vec<Vec<u8>>,
    pub asked_at_the_approving: Vec<Introduction>,
    pub asked_at_the_joining: Vec<Invitation>,
    pub end_at_the_approving: Option<PairingEnd>,
    pub end_at_the_joining: Option<PairingEnd>,
    pub has_joined: bool,
}

pub fn code() -> Code {
    Code::typed("4821 7301 9426").unwrap()
}

pub fn another_code_of_that_room() -> Code {
    loop {
        let other = Code::draw(4821).unwrap();
        if other.shown() != code().shown() {
            return other;
        }
    }
}

impl Pairing {
    pub fn between(member: Device, new: Device) -> Self {
        let record = member.founds_a_personal_group();
        Self::with_codes((member, new, record), code(), &code())
    }

    pub fn with_codes(
        (member, new, record): (Device, Device, Record),
        shown: Code,
        typed: &Code,
    ) -> Self {
        let (joining, first) = Joining::begin(typed, new.card.clone());
        let mut pairing = Self {
            member,
            new,
            record,
            approving: Approving::begin(shown, 0),
            joining,
            to_the_approving: VecDeque::from([first]),
            to_the_joining: VecDeque::new(),
            passed: Vec::new(),
            asked_at_the_approving: Vec::new(),
            asked_at_the_joining: Vec::new(),
            end_at_the_approving: None,
            end_at_the_joining: None,
            has_joined: false,
        };
        let events = pairing.approving.entered(0);
        pairing.note_at_the_approving(events);
        pairing
    }

    pub fn note_at_the_approving(&mut self, events: Vec<ApprovingEvent>) {
        for event in events {
            match event {
                ApprovingEvent::Send(bytes) => self.to_the_joining.push_back(bytes),
                ApprovingEvent::CompareWithTheRecord => {
                    let events = self.approving.compare_with(&self.record, LATER);
                    self.note_at_the_approving(events);
                }
                ApprovingEvent::AskThePerson(asked) => self.asked_at_the_approving.push(*asked),
                ApprovingEvent::Joined => self.has_joined = true,
                ApprovingEvent::Ended(end) => self.end_at_the_approving = Some(end),
            }
        }
    }

    pub fn note_at_the_joining(&mut self, events: Vec<JoiningEvent>) {
        for event in events {
            match event {
                JoiningEvent::Send(bytes) => self.to_the_approving.push_back(bytes),
                JoiningEvent::Sign(texts) => {
                    let events = self
                        .joining
                        .introduce(
                            &sign(&self.new.keys.device, &texts.for_the_device_key),
                            &sign(&self.new.keys.approval, &texts.for_the_approval_key),
                        )
                        .unwrap();
                    self.note_at_the_joining(events);
                }
                JoiningEvent::AskThePerson(asked) => self.asked_at_the_joining.push(*asked),
                JoiningEvent::Ended(end) => self.end_at_the_joining = Some(end),
            }
        }
    }

    pub fn pass(&mut self) {
        self.pass_with(|_, bytes| bytes);
    }

    pub fn pass_with(&mut self, change: impl Fn(usize, Vec<u8>) -> Vec<u8>) {
        loop {
            if let Some(bytes) = self.to_the_approving.pop_front() {
                let bytes = change(self.passed.len(), bytes);
                self.passed.push(bytes.clone());
                let events = self.approving.receive(&bytes, 0);
                self.note_at_the_approving(events);
            } else if let Some(bytes) = self.to_the_joining.pop_front() {
                let bytes = change(self.passed.len(), bytes);
                self.passed.push(bytes.clone());
                let events = self.joining.receive(&bytes, LATER);
                self.note_at_the_joining(events);
            } else {
                return;
            }
        }
    }

    pub fn approve(&mut self) {
        self.member.approves(&mut self.record, &self.new.card);
        let events = self
            .approving
            .approve(&self.record, self.member.id())
            .unwrap();
        self.note_at_the_approving(events);
    }

    pub fn join(&mut self) {
        let events = self.joining.joined().unwrap();
        self.note_at_the_joining(events);
    }
}

fn pairing() -> Pairing {
    Pairing::between(Device::new(1, "맥 미니"), Device::new(2, "집 맥북"))
}

fn finds(bytes: &[u8], searched: &[u8]) -> bool {
    bytes.windows(searched.len()).any(|part| part == searched)
}

#[test]
fn a_device_joins_with_a_code_and_the_yes_of_a_person_at_each_end() {
    let mut pairing = pairing();
    pairing.pass();
    assert_eq!(
        pairing.asked_at_the_approving,
        [Introduction {
            card: pairing.new.card.clone(),
            shown_name: "집 맥북".to_owned(),
            is_name_taken: false,
            digits: pairing.new.card.keys().digits(),
            is_a_member_already: false,
        }]
    );
    assert!(pairing.approving.may_be_approved(FIVE_MINUTES - 1));
    pairing.approve();
    pairing.pass();
    let [invitation] = pairing.asked_at_the_joining.as_slice() else {
        panic!("the person at the new device is asked once");
    };
    assert_eq!(invitation.approving, pairing.member.id());
    assert_eq!(invitation.record.to_bytes(), pairing.record.to_bytes());
    assert!(!pairing.has_joined);

    pairing.join();
    pairing.pass();
    assert!(pairing.has_joined);
    assert!(pairing.approving.is_over() && pairing.joining.is_over());
    assert_eq!(pairing.approving.outcome(), CodeOutcome::Matched);
    assert_eq!(
        (pairing.end_at_the_approving, pairing.end_at_the_joining),
        (None, None)
    );
}

#[test]
fn the_relay_reads_neither_the_secret_of_the_code_nor_what_follows_the_proof() {
    let mut pairing = pairing();
    pairing.pass();
    pairing.approve();
    pairing.pass();
    pairing.join();
    pairing.pass();
    let passed = pairing.passed.concat();
    let keys = pairing.new.card.keys();
    let statement = pairing.record.to_give()[0].to_bytes();
    let hidden: [&[u8]; 8] = [
        b"7301942",
        b"73019426",
        "집 맥북".as_bytes(),
        "맥 미니".as_bytes(),
        keys.device().bytes(),
        keys.approval().bytes(),
        keys.channel().bytes(),
        &statement[..64],
    ];
    for searched in hidden {
        assert!(!finds(&passed, searched), "{searched:?}");
    }
}

#[test]
fn a_shown_code_names_its_room_by_four_digits() {
    let approving = Approving::begin(code(), 0);
    assert_eq!(approving.code().room(), "4821");
    assert_eq!(approving.holds_until(), FIVE_MINUTES);
    assert_eq!(approving.outcome(), CodeOutcome::NobodyEntered);
}

#[test]
fn an_end_that_does_not_know_the_secret_ends_the_pairing_and_uses_the_code_up() {
    let (member, new) = (Device::new(1, "맥 미니"), Device::new(2, "집 맥북"));
    let record = member.founds_a_personal_group();
    let wrong = another_code_of_that_room();
    let mut pairing = Pairing::with_codes((member, new.clone(), record), code(), &wrong);
    pairing.pass();
    assert_eq!(
        (pairing.end_at_the_approving, pairing.end_at_the_joining),
        (
            Some(PairingEnd::CodeDidNotMatch),
            Some(PairingEnd::CodeDidNotMatch)
        )
    );
    assert_eq!(pairing.asked_at_the_approving, []);
    assert_eq!(pairing.approving.outcome(), CodeOutcome::Failed);
    assert!(!finds(&pairing.passed.concat(), "집 맥북".as_bytes()));

    let (_, with_the_right_digits) = Joining::begin(&code(), new.card);
    assert_eq!(pairing.approving.entered(1), []);
    assert_eq!(pairing.approving.receive(&with_the_right_digits, 1), []);
}

#[test]
fn a_device_that_leaves_before_its_proof_uses_the_code_up() {
    let mut approving = Approving::begin(code(), 0);
    let sent = approving.entered(0);
    assert!(matches!(sent.as_slice(), [ApprovingEvent::Send(_)]));
    assert_eq!(
        approving.left(),
        [ApprovingEvent::Ended(PairingEnd::OtherEndLeft)]
    );
    assert_eq!(approving.outcome(), CodeOutcome::Failed);
    let (_, first) = Joining::begin(&code(), Device::new(2, "집 맥북").card);
    assert_eq!(approving.entered(1), []);
    assert_eq!(approving.receive(&first, 1), []);
}

#[test]
fn a_code_ends_after_five_minutes_unless_the_device_was_approved() {
    let mut nobody = Approving::begin(code(), 0);
    assert_eq!(nobody.tick(FIVE_MINUTES - 1), []);
    assert_eq!(
        nobody.tick(FIVE_MINUTES),
        [ApprovingEvent::Ended(PairingEnd::CodeExpired)]
    );
    assert_eq!(nobody.entered(FIVE_MINUTES), []);
    assert_eq!(nobody.outcome(), CodeOutcome::NobodyEntered);

    let mut late = pairing();
    late.pass();
    assert!(!late.approving.may_be_approved(FIVE_MINUTES));
    let events = late.approving.tick(FIVE_MINUTES + 60_000);
    late.note_at_the_approving(events);
    late.pass();
    assert_eq!(late.end_at_the_joining, Some(PairingEnd::CodeExpired));
    let record = late.record.clone();
    let refused = late.approving.approve(&record, late.member.id());
    assert!(matches!(refused, Err(Failure::NotItsTurn)));

    let mut approved = pairing();
    approved.pass();
    approved.approve();
    assert_eq!(approved.approving.tick(FIVE_MINUTES + 60_000), []);
    approved.pass();
    approved.join();
    let last = approved.to_the_approving.pop_front().unwrap();
    assert_eq!(
        approved.approving.receive(&last, FIVE_MINUTES + 60_000),
        [ApprovingEvent::Joined]
    );
}

#[test]
fn a_code_ends_when_the_person_cancels_and_when_the_relay_is_lost() {
    let mut cancelled = Approving::begin(code(), 0);
    assert_eq!(
        cancelled.cancel(),
        [ApprovingEvent::Ended(PairingEnd::Cancelled)]
    );
    let mut cut = Approving::begin(code(), 0);
    assert_eq!(
        cut.lost_the_relay(),
        [ApprovingEvent::Ended(PairingEnd::PairingBroken)]
    );
    for mut approving in [cancelled, cut] {
        assert_eq!(approving.entered(1), []);
        assert_eq!(approving.outcome(), CodeOutcome::NobodyEntered);
    }
}

#[test]
fn a_person_refuses_the_device_and_the_record_stays_as_it_was() {
    let mut pairing = pairing();
    pairing.pass();
    let before = pairing.record.to_bytes();
    let events = pairing.approving.refuse();
    pairing.note_at_the_approving(events);
    pairing.pass();
    assert_eq!(pairing.end_at_the_approving, Some(PairingEnd::NotApproved));
    assert_eq!(pairing.end_at_the_joining, Some(PairingEnd::NotApproved));
    assert_eq!(pairing.record.to_bytes(), before);
    assert_eq!(pairing.approving.entered(1), []);
}

#[test]
fn a_person_at_the_new_device_cancels_and_the_approving_device_learns_no_joining() {
    let mut pairing = pairing();
    pairing.pass();
    pairing.approve();
    pairing.pass();
    let events = pairing.joining.cancel();
    pairing.note_at_the_joining(events);
    pairing.pass();
    assert_eq!(pairing.end_at_the_approving, Some(PairingEnd::Cancelled));
    assert!(!pairing.has_joined);
}

#[test]
fn a_cut_before_the_approval_ends_both_ends_as_they_were() {
    let mut pairing = pairing();
    pairing.pass();
    let before = pairing.record.to_bytes();
    let events = pairing.approving.left();
    pairing.note_at_the_approving(events);
    let events = pairing.joining.lost_the_relay();
    pairing.note_at_the_joining(events);
    assert_eq!(pairing.end_at_the_approving, Some(PairingEnd::OtherEndLeft));
    assert_eq!(pairing.end_at_the_joining, Some(PairingEnd::PairingBroken));
    assert!(!pairing.approving.may_be_approved(1));
    assert_eq!(pairing.record.to_bytes(), before);
}

#[test]
fn a_pairing_that_was_cut_after_the_approval_is_finished_with_a_new_code() {
    let mut first = pairing();
    first.pass();
    first.approve();
    first.to_the_joining.clear();
    let events = first.approving.left();
    first.note_at_the_approving(events);
    assert!(!first.has_joined);

    let ends = (first.member, first.new, first.record);
    let mut second = Pairing::with_codes(ends, code(), &code());
    second.pass();
    assert!(second.asked_at_the_approving[0].is_a_member_already);
    let count = second.record.count_of_statements();
    let events = second
        .approving
        .approve(&second.record, second.member.id())
        .unwrap();
    second.note_at_the_approving(events);
    second.pass();
    second.join();
    second.pass();
    assert!(second.has_joined);
    let joined = &second.asked_at_the_joining[0].record;
    assert_eq!(joined.count_of_statements(), count);
    assert_eq!(joined.members_at(LATER).len(), 2);
}

pub fn approved_with_a_record_of_two_messages() -> Pairing {
    let mut pairing = pairing();
    let with_a_long_name = Device::new(3, &"긴 이름 ".repeat(90));
    for _ in 0..80 {
        pairing
            .member
            .approves(&mut pairing.record, &with_a_long_name.card);
    }
    pairing.pass();
    pairing.approve();
    assert!(pairing.record.to_bytes().len() > 100 * 1_024);
    assert_eq!(pairing.to_the_joining.len(), 2);
    pairing
}

#[test]
fn a_record_longer_than_a_message_passes_whole() {
    let mut pairing = approved_with_a_record_of_two_messages();
    pairing.pass();
    assert_eq!(
        pairing.asked_at_the_joining[0].record.to_bytes(),
        pairing.record.to_bytes()
    );
}
