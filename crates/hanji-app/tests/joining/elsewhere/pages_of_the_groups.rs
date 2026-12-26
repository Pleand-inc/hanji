#![cfg(test)]

use hanji_app::others::time_of_day::day_and_time;
use hanji_configuration::pipe::told::Told;
use hanji_trust::{Approval, Body, GroupKind, Record};

use super::clocks_of_a_test::seconds;
use super::device::{Device, GROUP_OF_A_FOUNDING, approve};
use super::trusting::{OF_A_COLLEAGUE, last_body, number};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers, record_founded_by};

const LOST: &str = "잃은 맥";
const OF_AN_ADMINISTRATOR: &str = "관리자 맥";
const ORGANISATION: &str = "플랜드";
const ADD_A_DEVICE: &str = "기기 추가";
const A_DAY: u64 = 86_400;

fn founded_by_this_computer(
    others: &WorldWithOthers,
    (kind, at): (GroupKind, u64),
    approvals: Vec<Body>,
) -> Record {
    let own = &others.trust.own;
    let founding = (GROUP_OF_A_FOUNDING, own.founding(kind));
    let mut record = Record::founded_by(own.states(founding, (at, number(200)))).unwrap();
    let group = record.group();
    let approvals = (1..)
        .zip(approvals)
        .map(|(place, body)| own.states((group, body), (at + place, number(201))))
        .collect();
    record.take(approvals);
    record
}

fn is_told_of(others: &mut WorldWithOthers, record: Record) {
    let place = others.trust.record(record.kind());
    *place = Some(record);
    others.trust.tell_everything();
    others.steps(2);
}

fn opens_the_removal(others: &mut WorldWithOthers, (name, button): (&str, &str)) {
    others.open_the_list();
    others.press_beside(name, "관리");
    others.press(button);
}

fn entries(others: &mut WorldWithOthers) -> Vec<String> {
    let labels = others.panel().into_iter();
    labels
        .filter(|label| label.contains("함께 제거해요") || label.contains("남겨요"))
        .collect()
}

#[test]
fn the_screen_of_a_removal_names_the_time_of_an_entry_and_what_goes_with_it() {
    let mut others = WorldWithOthers::of(&[]);
    let lost = Device::named(LOST, 91);
    let (at_work, laptop) = (Device::named(AT_WORK, 92), Device::named(LAPTOP, 93));
    let yesterday = seconds() - A_DAY;
    let founded = (GroupKind::Personal, yesterday - A_DAY);
    let mut record = founded_by_this_computer(&others, founded, vec![approve(lost.card())]);
    let group = record.group();
    record.take(vec![
        lost.states_elsewhere(group, (approve(at_work.card()), yesterday)),
        at_work.states_elsewhere(group, (approve(laptop.card()), yesterday + 60)),
    ]);
    is_told_of(&mut others, record);
    opens_the_removal(&mut others, (LOST, "내 기기에서 제거"));
    let time = day_and_time(yesterday);
    assert_eq!(
        entries(&mut others),
        [format!(
            "회사 맥 추가. {time}. 함께 제거해요. 이 기기가 추가한 기기: 집 맥북"
        )]
    );

    others.press("제거");
    others.act_until_done();
    let members = others
        .trust
        .personal
        .as_ref()
        .unwrap()
        .members_at(seconds());
    let members: Vec<_> = members.into_iter().map(|member| member.device).collect();
    assert_eq!(members, [others.trust.own.id()]);
}

#[test]
fn the_screen_of_a_removal_lists_the_renewals_and_the_administrators_of_an_administrator() {
    let mut others = WorldWithOthers::of(&[]);
    let removed = Device::named(OF_AN_ADMINISTRATOR, 91);
    let (at_work, laptop) = (Device::named(AT_WORK, 92), Device::named(LAPTOP, 93));
    let yesterday = seconds() - A_DAY;
    let as_an_administrator = Body::Approve(Approval {
        card: removed.card().clone(),
        administrator: true,
    });
    let approvals = vec![
        as_an_administrator,
        approve(at_work.card()),
        approve(laptop.card()),
    ];
    let founded = (GroupKind::Organisation, yesterday - A_DAY);
    let mut record = founded_by_this_computer(&others, founded, approvals);
    let group = record.group();
    record.take(vec![
        removed.states_elsewhere(group, (Body::Renew(vec![at_work.id()]), yesterday)),
        removed.states_elsewhere(
            group,
            (Body::MakeAdministrator(laptop.id()), yesterday + 60),
        ),
    ]);
    is_told_of(&mut others, record);
    opens_the_removal(&mut others, (OF_AN_ADMINISTRATOR, "조직에서 제거"));
    let renewal = format!("회사 맥 연장. {}. ", day_and_time(yesterday));
    let made = format!("집 맥북 관리자로 지정. {}. ", day_and_time(yesterday + 60));
    let [goes, stays] = ["함께 제거해요", "남겨요"];
    assert_eq!(
        entries(&mut others),
        [format!("{renewal}{goes}"), format!("{made}{goes}")]
    );
    others.press_beside(&renewal, "남기기");
    assert_eq!(
        entries(&mut others),
        [format!("{renewal}{stays}"), format!("{made}{goes}")]
    );
    others.press_beside(&made, "남기기");
    assert_eq!(
        entries(&mut others),
        [format!("{renewal}{stays}"), format!("{made}{stays}")]
    );

    others.press_below_the_rows("제거");
    others.act_until_done();
    let Body::Remove(removal) = last_body(&others) else {
        panic!("{:?} is no removal", last_body(&others));
    };
    assert_eq!(removal.device, removed.id());
    assert_eq!(removal.kept.len(), 2);
}

#[test]
fn the_screen_of_a_removal_marks_each_of_two_devices_by_itself() {
    let mut others = WorldWithOthers::of(&[]);
    let lost = Device::named(LOST, 91);
    let (at_work, laptop) = (Device::named(AT_WORK, 92), Device::named(LAPTOP, 93));
    let yesterday = seconds() - A_DAY;
    let founded = (GroupKind::Personal, yesterday - A_DAY);
    let mut record = founded_by_this_computer(&others, founded, vec![approve(lost.card())]);
    let group = record.group();
    record.take(vec![
        lost.states_elsewhere(group, (approve(at_work.card()), yesterday)),
        lost.states_elsewhere(group, (approve(laptop.card()), yesterday + 60)),
    ]);
    is_told_of(&mut others, record);
    opens_the_removal(&mut others, (LOST, "내 기기에서 제거"));
    let first = format!("회사 맥 추가. {}. ", day_and_time(yesterday));
    let second = format!("집 맥북 추가. {}. ", day_and_time(yesterday + 60));
    let [goes, stays] = ["함께 제거해요", "남겨요"];
    assert_eq!(
        entries(&mut others),
        [format!("{first}{goes}"), format!("{second}{goes}")]
    );
    others.press_beside(&second, "남기기");
    assert_eq!(
        entries(&mut others),
        [format!("{first}{goes}"), format!("{second}{stays}")]
    );
    others.press_beside(&second, "함께 제거");
    assert_eq!(
        entries(&mut others),
        [format!("{first}{goes}"), format!("{second}{goes}")]
    );
    assert_eq!(others.trust.acts, []);
}

#[test]
fn the_app_of_a_member_offers_no_new_device_for_an_organisation_that_it_does_not_administer() {
    let mut others = WorldWithOthers::of(&[]);
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = others.trust.own.clone();
    let record = record_founded_by(&colleague, (GroupKind::Organisation, &[&own]));
    is_told_of(&mut others, record);
    others.open_the_list();
    assert!(others.panel_shows(ORGANISATION));
    assert!(!others.panel_shows(ADD_A_DEVICE));

    let founded = (GroupKind::Organisation, seconds() - 60);
    let administered = founded_by_this_computer(&others, founded, Vec::new());
    is_told_of(&mut others, administered);
    assert!(others.panel_shows(ORGANISATION));
    assert!(others.panel_shows(ADD_A_DEVICE));
}

#[test]
fn the_screen_of_letting_a_device_in_says_what_it_can_do_before_the_person_confirms() {
    let mut others = WorldWithOthers::of(&[]);
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let another = Device::named("하나의 맥", 91);
    let approvals = vec![approve(colleague.card()), approve(another.card())];
    let founded = (GroupKind::Organisation, seconds() - 60);
    let record = founded_by_this_computer(&others, founded, approvals);
    is_told_of(&mut others, record);
    others.open_the_list();
    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("이 컴퓨터 열게 하기");
    assert!(others.panel_shows("지수의 맥에서 이 컴퓨터의 모든 탭을 보고 명령을 실행할 수 있어요"));
    assert_eq!(others.trust.acts, []);
    assert_eq!(others.enclave.questions(), [""; 0]);

    others.press("이 컴퓨터 열게 하기");
    others.act_until_done();
    assert_eq!(others.trust.let_in, [colleague.id()]);
}

#[test]
fn an_entry_that_is_kept_by_two_presses_within_a_second_stays_kept() {
    let mut others = WorldWithOthers::of(&[]);
    let lost = Device::named(LOST, 91);
    let at_work = Device::named(AT_WORK, 92);
    let yesterday = seconds() - A_DAY;
    let founded = (GroupKind::Personal, yesterday - A_DAY);
    let mut record = founded_by_this_computer(&others, founded, vec![approve(lost.card())]);
    let approval = (approve(at_work.card()), yesterday);
    record.take(vec![lost.states_elsewhere(record.group(), approval)]);
    is_told_of(&mut others, record);
    opens_the_removal(&mut others, (LOST, "내 기기에서 제거"));
    others.lets_the_elements_be_told();
    let number = others.world.told_number_of("남기기");
    for _ in 0..2 {
        others.world.tell(Told::Pressed(number));
        let time = day_and_time(yesterday);
        assert_eq!(
            entries(&mut others),
            [format!("회사 맥 추가. {time}. 남겨요")]
        );
    }
}
