#![cfg(test)]

use hanji_channel::{
    Approving, ApprovingEvent, Code, Joining, JoiningEvent, PairingEnd, TextsToSign,
};
use hanji_protocol::trust::{FromApp, Pairing, PairingResult};
use hanji_trust::{Act, GroupKind, Record, Signature, Widening};
use p256::ecdsa::signature::Signer;

use super::clocks_of_a_test::{milliseconds, seconds};
use super::device::{Device, approve};
use super::relay_of_a_test::DIGITS_OF_THE_ROOM;
use super::trust_of_a_test::identity;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers, record_founded_by};

const ABOUT_THE_CODE: &str =
    "추가할 기기에서 이 코드를 입력해 주세요. 이 코드를 다른 사람에게 보내지 마세요";
const NOT_JOINED: &str =
    "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요";

pub(super) struct NewDevice {
    pub(super) device: Device,
    joining: Joining,
    pub(super) was_invited: bool,
    pub(super) ended: Option<PairingEnd>,
}

fn signatures_of(device: &Device, texts: &TextsToSign) -> (Signature, Signature) {
    let by_the_approval_key: p256::ecdsa::Signature =
        device.person.approval.sign(&texts.for_the_approval_key);
    (
        device.proves(&texts.for_the_device_key),
        Signature::from_bytes(by_the_approval_key.to_bytes().into()),
    )
}

impl NewDevice {
    pub(super) fn enters_the_room(others: &WorldWithOthers, code: &Code) -> Self {
        Self::enters_as(others, (code, Device::named(LAPTOP, 70)))
    }

    pub(super) fn enters_as(others: &WorldWithOthers, (code, device): (&Code, Device)) -> Self {
        let (joining, message) = Joining::begin(code, device.card().clone());
        others.relay.tells_that_the_other_end_entered();
        others.relay.puts_into_the_room(message);
        Self {
            device,
            joining,
            was_invited: false,
            ended: None,
        }
    }

    fn take(&mut self, others: &WorldWithOthers, events: Vec<JoiningEvent>) {
        for event in events {
            match event {
                JoiningEvent::Send(frame) => others.relay.puts_into_the_room(frame),
                JoiningEvent::Sign(texts) => {
                    let (by_the_device, by_the_approval) = signatures_of(&self.device, &texts);
                    let shown = self.joining.introduce(&by_the_device, &by_the_approval);
                    self.take(others, shown.unwrap());
                }
                JoiningEvent::AskThePerson(_) => self.was_invited = true,
                JoiningEvent::Ended(end) => self.ended = Some(end),
            }
        }
    }

    pub(super) fn goes_on_until(
        &mut self,
        others: &mut WorldWithOthers,
        is_so: impl Fn(&Self, &mut WorldWithOthers) -> bool,
    ) {
        for _ in 0..5_000 {
            if is_so(self, others) {
                return;
            }
            others.steps(1);
            for frame in others.relay.came_from_the_room() {
                let events = self.joining.receive(&frame, seconds());
                self.take(others, events);
            }
        }
        panic!("the pairing stood still: {:?}", others.panel());
    }

    pub(super) fn joins(&mut self, others: &WorldWithOthers) {
        let events = self.joining.joined().unwrap();
        self.take(others, events);
    }

    pub(super) fn cancels(&mut self, others: &WorldWithOthers) {
        let events = self.joining.cancel();
        self.take(others, events);
    }
}

pub(super) fn shown_code(others: &mut WorldWithOthers) -> Code {
    let rooms_before = others.relay.count_of_the_rooms;
    others.press("기기 추가");
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > rooms_before
    });
    others.steps(5);
    let labels = others.panel();
    let position = labels
        .iter()
        .position(|label| label.starts_with(DIGITS_OF_THE_ROOM))
        .unwrap();
    assert!(labels.iter().any(|label| label == ABOUT_THE_CODE));
    assert!(
        labels
            .iter()
            .any(|label| label.ends_with("까지 쓸 수 있어요"))
    );
    Code::typed(&labels[position]).unwrap()
}

pub(super) fn asks_whether_to_add() -> (WorldWithOthers, NewDevice) {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    let code = shown_code(&mut others);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    (others, new)
}

pub(super) fn is_shown_as_not_joined(others: &mut WorldWithOthers) -> bool {
    others
        .panel()
        .iter()
        .any(|label| label.ends_with(NOT_JOINED))
}

pub(super) fn results(others: &WorldWithOthers) -> Vec<PairingResult> {
    others
        .trust
        .heard
        .iter()
        .filter_map(|message| {
            if let FromApp::Pairing(Pairing::Ended { result, .. }) = message {
                Some(*result)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_device_is_added_after_the_person_compared_its_digits() {
    let (mut others, mut new) = asks_whether_to_add();
    let labels = others.panel();
    for text in [
        new.device.card().keys().digits().as_str(),
        "추가할 기기에 같은 숫자가 보일 때만 추가해 주세요. 이름은 그 기기가 보낸 거예요",
        "집 맥북에서 내 기기 중 다른 기기에서 열기가 켜져 있는 모든 컴퓨터를 열 수 있어요",
    ] {
        assert!(labels.iter().any(|label| label == text), "{labels:?}");
    }
    others.press("추가");
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    let Act::State(statement) = others.trust.last_act() else {
        panic!("{:?} is no statement", others.trust.last_act());
    };
    assert_eq!(*statement.body(), approve(new.device.card()));
    let digits = new.device.card().keys().digits();
    let question = format!("기기 추가: {LAPTOP} ({digits})");
    assert_eq!(others.enclave.questions(), [question]);
    assert_eq!(others.world.notice(), Some("집 맥북을 추가했어요"));
    new.joins(&others);
    new.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    let pairings = [
        FromApp::Pairing(Pairing::Started),
        FromApp::Pairing(Pairing::Ended {
            device: Some(identity(new.device.id())),
            result: PairingResult::Joined,
        }),
    ];
    assert_eq!(others.trust.heard, pairings);
    others.open_the_list();
    assert!(others.panel_shows(LAPTOP));
    assert!(!is_shown_as_not_joined(&mut others));
}

#[test]
fn a_device_that_the_person_cancels_or_leaves_with_the_list_is_told_that_it_was_not_added() {
    let cancels: fn(&mut WorldWithOthers) = |others| others.press("취소");
    let closes_the_list: fn(&mut WorldWithOthers) = |others| {
        others.open_the_list();
        others.press("닫기");
    };
    for ends in [cancels, closes_the_list] {
        let (mut others, mut new) = asks_whether_to_add();
        let before = others.trust.personal.as_ref().unwrap().to_bytes();
        ends(&mut others);
        new.goes_on_until(&mut others, |new, _| new.ended.is_some());
        assert_eq!(new.ended, Some(PairingEnd::NotApproved));
        assert_eq!(results(&others), [PairingResult::NotApproved]);
        assert_eq!(others.trust.acts, []);
        let after = others.trust.personal.as_ref().unwrap().to_bytes();
        assert_eq!(after, before);
        others.wait_until("the end of the room of the code", |others| {
            others.relay.the_room_was_left()
        });
    }
}

#[test]
fn a_device_that_was_approved_and_did_not_join_is_shown() {
    let (mut others, mut new) = asks_whether_to_add();
    others.press("추가");
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    others.relay.closes_the_room();
    others.wait_until("the end of the pairing", |others| {
        !results(others).is_empty()
    });
    others.open_the_list();
    assert!(is_shown_as_not_joined(&mut others));
    others.press_beside(LAPTOP, "관리");
    assert!(is_shown_as_not_joined(&mut others));
    assert!(others.panel_shows("내 기기에서 제거"));
}

#[test]
fn a_cut_before_the_approval_takes_the_question_away() {
    let (mut others, _new) = asks_whether_to_add();
    others.relay.closes_the_room();
    others.wait_until("the end of the pairing", |others| {
        !results(others).is_empty()
    });
    others.steps(2);
    assert!(!others.panel_shows("추가"));
    assert_eq!(others.trust.acts, []);
}

#[test]
fn a_slip_of_the_finger_is_told_before_the_relay_is_asked() {
    let mut others = WorldWithOthers::of(&[]);
    let code = Code::draw(412).unwrap();
    let shown = code.shown();
    let last = shown.chars().last().unwrap();
    let wrong = if last == '0' { "1" } else { "0" };
    let typed = format!("{}{wrong}", shown.strip_suffix(last).unwrap());
    others.open_the_list();
    others.press("코드 입력");
    others.world.confirm(&typed);
    others.press("참여");
    others.steps(50);
    assert!(others.panel_shows("코드가 맞지 않아요. 다시 확인해 주세요"));
    assert_eq!(others.relay.count_of_the_guests, 0);
}

pub(super) struct ApprovingDevice {
    pub(super) device: Device,
    pub(super) record: Record,
    approving: Approving,
    pub(super) withholds_the_record: bool,
    pub(super) has_approved: bool,
    pub(super) has_joined: bool,
    ended: Option<PairingEnd>,
}

pub(super) fn enters_a_code_from(
    others: &mut WorldWithOthers,
    (device, record): (Device, Record),
) -> ApprovingDevice {
    let code = Code::draw(412).unwrap();
    let rooms_before = others.relay.count_of_the_rooms;
    others.open_the_list();
    others.press("코드 입력");
    others.world.confirm(&code.shown());
    others.press("참여");
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > rooms_before
    });
    let mut other = ApprovingDevice {
        device,
        record,
        approving: Approving::begin(code, milliseconds()),
        withholds_the_record: false,
        has_approved: false,
        has_joined: false,
        ended: None,
    };
    let entered = other.approving.entered(milliseconds());
    other.take(others, entered);
    other
}

impl ApprovingDevice {
    fn take(&mut self, others: &WorldWithOthers, events: Vec<ApprovingEvent>) {
        for event in events {
            match event {
                ApprovingEvent::Send(frame) => others.relay.puts_into_the_room(frame),
                ApprovingEvent::CompareWithTheRecord => {
                    let asked = self.approving.compare_with(&self.record, seconds());
                    self.take(others, asked);
                }
                ApprovingEvent::AskThePerson(introduction) => {
                    let body = approve(&introduction.card);
                    let group = self.record.group();
                    let approval = self.device.states_elsewhere(group, (body, seconds()));
                    self.record.take(vec![approval]);
                    self.has_approved = true;
                    if !self.withholds_the_record {
                        let given = self.approving.approve(&self.record, self.device.id());
                        self.take(others, given.unwrap());
                    }
                }
                ApprovingEvent::Joined => self.has_joined = true,
                ApprovingEvent::Ended(end) => self.ended = Some(end),
            }
        }
    }

    pub(super) fn goes_on_until(
        &mut self,
        others: &mut WorldWithOthers,
        is_so: impl Fn(&Self, &mut WorldWithOthers) -> bool,
    ) {
        for _ in 0..5_000 {
            if is_so(self, others) {
                return;
            }
            others.steps(1);
            for frame in others.relay.came_from_the_room() {
                let events = self.approving.receive(&frame, milliseconds());
                self.take(others, events);
            }
        }
        panic!(
            "the pairing stood still, ended with {:?}: {:?}",
            self.ended,
            others.panel()
        );
    }

    pub(super) fn invites(&mut self, others: &mut WorldWithOthers) {
        let name = self.device.card().name();
        let digits = self.device.card().keys().digits();
        let question = format!("{name} ({digits})에서 보낸 내 기기에 참여할까요?");
        self.goes_on_until(others, |_, others| others.panel_shows(&question));
    }
}

#[test]
fn a_new_device_joins_the_group_that_the_code_came_from() {
    let mut others = WorldWithOthers::of(&[]);
    others.trust.is_open = true;
    others.trust.tell_everything();
    others.steps(2);
    let device = Device::named(AT_WORK, 80);
    let digits = device.card().keys().digits();
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let mut other = enters_a_code_from(&mut others, (device, record));
    other.invites(&mut others);
    assert!(others.panel_shows(
        "참여하면 다른 기기에서 열기가 켜져 있는 동안 이 그룹의 기기에서 이 컴퓨터를 열 수 있어요"
    ));
    assert_eq!(others.trust.acts, []);
    others.press("참여");
    other.goes_on_until(&mut others, |other, _| other.has_joined);
    others.steps(2);
    let own = others.trust.own.clone();
    let joined = Widening::Join(other.record.to_bytes());
    let number = hanji_trust::ActNumber::from_bytes([1; 16]);
    assert_eq!(*others.trust.last_act(), own.widens(joined, number));
    let own_digits = own.card.keys().digits();
    assert_eq!(
        others.enclave.questions(),
        [
            format!("그룹에 참여 요청: 내 맥 ({own_digits})"),
            format!("내 기기 참여: 회사 맥 ({digits})"),
        ]
    );
    assert_eq!(results(&others), [PairingResult::Joined]);
    assert_eq!(
        others.world.notice(),
        Some(
            "내 기기에 참여해서 다른 기기에서 열기를 껐어요. 이 컴퓨터를 열 수 있게 하려면 다시 켜 주세요"
        )
    );
}
