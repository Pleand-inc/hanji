#![cfg(test)]

use hanji_protocol::trust::OwnKeys;
use hanji_trust::{Body, Founding, GroupKind, Record};

use super::clocks_of_a_test::seconds;
use super::device::{Device, GROUP_OF_A_FOUNDING, approve, remove};
use super::pairing::enters_a_code_from;
use super::trusting::{
    IS_ON, LET_IN, OF_A_COLLEAGUE, founds_an_organisation_with_a_colleague, open_removal,
};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};

const REMOVED: &str = "옛 맥";
const SECONDS_SINCE_THE_FOUNDING: u64 = 60;
const NAME_THAT_DISGUISES_ITSELF: &str = "집\n 맥\u{202E}북";
const ORGANISATION_THAT_DISGUISES_ITSELF: &str = "플\n랜\u{202E}드";

fn organisation_of(founder: &Device, name: &str) -> Record {
    let founding = Body::Found(Founding {
        kind: GroupKind::Organisation,
        name: name.to_owned(),
        founder: founder.card().clone(),
    });
    let at = seconds() - SECONDS_SINCE_THE_FOUNDING;
    let statement = founder.states_elsewhere(GROUP_OF_A_FOUNDING, (founding, at));
    Record::founded_by(statement).unwrap()
}

fn holds_no_disguise(texts: &[String]) {
    let texts = texts.concat();
    assert!(!texts.contains(['\n', '\u{202E}']), "{texts:?}");
}

#[test]
fn an_app_that_is_opened_shows_the_whole_trust_that_the_own_holder_tells() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP, REMOVED]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    let [at_work, laptop, removed] = [AT_WORK, LAPTOP, REMOVED].map(|name| others.device(name));
    others.trust.is_open = true;
    others.trust.attached = vec![laptop];
    others.trust.let_in = vec![colleague.id()];
    others.trust.removals = vec![open_removal(removed, vec![at_work])];
    others.states(AT_WORK, remove(removed));

    others.start_the_app_again();
    others.open_the_list();
    for text in [
        IS_ON,
        "내 기기",
        AT_WORK,
        LAPTOP,
        "플랜드",
        OF_A_COLLEAGUE,
        LET_IN,
        "목록에서 빼기",
        "집 맥북에서 보고 있어요",
        "회사 맥은 옛 맥의 제거를 아직 알리지 않았어요. 옛 맥에서 그 컴퓨터를 아직 열 수 있어요. 그 컴퓨터에서 직접 다른 기기에서 열기를 끌 수 있어요",
    ] {
        assert!(others.panel_shows(text), "{text}");
    }
    assert!(!others.panel_shows(REMOVED));
    assert_eq!(others.relay.count_of_the_guests, 0);
}

#[test]
fn keys_of_another_computer_are_offered_to_be_made_anew_and_the_terminals_work() {
    let mut others = WorldWithOthers::of(&[]);
    others.trust.keys = OwnKeys::OfAnotherComputer;
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    assert!(others.panel_shows(
        "다른 컴퓨터의 연결 설정이 있어요. 이 컴퓨터를 연결하려면 연결 설정을 새로 해 주세요"
    ));
    others.press("연결 설정 새로 하기");
    assert!(others.panel_shows("새로 하기"));
    others.press("취소");
    others.press("닫기");
    others.world.type_text("ls");
    assert_eq!(others.world.holder.typed_into(10), b"ls");
}

#[test]
fn names_that_disguise_themselves_are_shown_on_one_line_by_a_device_that_approved_neither() {
    let mut others = WorldWithOthers::of(&[NAME_THAT_DISGUISES_ITSELF]);
    let member = others.computers[0].id();
    let colleague = Device::named("지수의\n 맥\u{202E}", 90);
    let mut organisation = organisation_of(&colleague, ORGANISATION_THAT_DISGUISES_ITSELF);
    let approval = (approve(&others.trust.own.card), seconds());
    organisation.take(vec![
        colleague.states_elsewhere(organisation.group(), approval),
    ]);
    others.trust.organisation = Some(organisation);
    others.trust.attached = vec![member];
    others.trust.tell_everything();
    others.wait_for_the_notice("집 맥북에서 보고 있어요");
    others.open_the_list();
    for text in [LAPTOP, OF_A_COLLEAGUE, "플랜드", "집 맥북에서 보고 있어요"] {
        assert!(others.panel_shows(text), "{text}");
    }
    holds_no_disguise(&others.panel());

    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("이 컴퓨터 열게 하기");
    holds_no_disguise(&others.panel());
    others.press("이 컴퓨터 열게 하기");
    others.act_until_done();
    let digits = colleague.card().keys().digits();
    let question = format!("이 컴퓨터 열게 하기: 지수의 맥 ({digits})");
    assert_eq!(others.enclave.questions(), [question]);
}

#[test]
fn the_question_before_a_joining_names_the_organisation_on_one_line() {
    let mut others = WorldWithOthers::of(&[]);
    let colleague = Device::named(NAME_THAT_DISGUISES_ITSELF, 90);
    let digits = colleague.card().keys().digits();
    let organisation = organisation_of(&colleague, ORGANISATION_THAT_DISGUISES_ITSELF);
    let mut other = enters_a_code_from(&mut others, (colleague, organisation));
    let invitation = format!("집 맥북 ({digits})에서 보낸 플랜드에 참여할까요?");
    other.goes_on_until(&mut others, |_, others| others.panel_shows(&invitation));
    others.press("참여");
    other.goes_on_until(&mut others, |other, _| other.has_joined);
    let asked = others.enclave.questions();
    assert_eq!(
        asked.last(),
        Some(&format!("플랜드 참여: 집 맥북 ({digits})"))
    );
}
