#![cfg(test)]

use crate::world::{
    DAY, Device, Group, START, approve, approve_as_administrator, at, holds_a_group, ids, joins,
    lets_in, number, of_a_later_version, remove, renew, turns_it_on,
};
use hanji_trust::bytes::with_its_length;
use hanji_trust::{
    Act, Answer, Files, Narrowing, Trust, Way, Widening, bytes_of_statements, statements_in,
};

const NOW: u64 = START + DAY;

struct Computer {
    own: Device,
    colleague: Device,
    both: Device,
    personal: Group,
    organisation: Group,
    trust: Trust,
}

fn open_computer() -> Computer {
    let own = Device::new(1, "집 맥북");
    let (colleague, both) = (Device::new(2, "지수의 맥"), Device::new(3, "내 노트북"));
    let (mut personal, mut organisation) = (Group::personal(&own), Group::organisation(&own));
    personal.takes(&own)(START + 1, approve(&both));
    organisation.takes(&own)(START + 2, approve(&colleague));
    organisation.takes(&own)(START + 3, approve(&both));
    let trust = joins(&holds_a_group(&own, &personal), &own, &organisation);
    Computer {
        trust: turns_it_on(&trust, &own),
        own,
        colleague,
        both,
        personal,
        organisation,
    }
}

fn way(group: &Group, device: &Device) -> Way {
    Way {
        group: group.id,
        device: device.id(),
    }
}

#[test]
fn a_computer_that_is_not_open_answers_nothing_and_a_member_opens_it_once_it_is() {
    let computer = open_computer();
    let to = way(&computer.personal, &computer.both);
    assert_eq!(computer.trust.answer_to(to, NOW), Answer::Open);
    let off = computer
        .trust
        .after(&Act::Narrow(Narrowing::TurnOff), at(NOW))
        .unwrap();
    for (group, device) in [
        (&computer.personal, &computer.both),
        (&computer.organisation, &computer.colleague),
    ] {
        assert_eq!(off.answer_to(way(group, device), NOW), Answer::Nothing);
    }
}

#[test]
fn a_device_of_no_group_gets_no_answer_whatever_group_it_names() {
    let computer = open_computer();
    let stranger = Device::new(9, "낯선 맥");
    let elsewhere = Group::personal(&stranger);
    for group in [&computer.personal, &computer.organisation, &elsewhere] {
        assert_eq!(
            computer.trust.answer_to(way(group, &stranger), NOW),
            Answer::Nothing
        );
    }
    let of_the_other_group = way(&computer.personal, &computer.colleague);
    assert_eq!(
        computer.trust.answer_to(of_the_other_group, NOW),
        Answer::Nothing
    );
}

#[test]
fn a_device_of_the_organisation_opens_the_computer_after_its_person_let_that_one_in() {
    let mut computer = open_computer();
    let administrator = Device::new(4, "관리자 맥");
    let approval = computer.own.states(computer.organisation.id)(
        START + 4,
        approve_as_administrator(&administrator),
    );
    computer.trust.take(vec![approval], NOW);
    let to_the_colleague = way(&computer.organisation, &computer.colleague);
    assert_eq!(
        computer.trust.answer_to(to_the_colleague, NOW),
        Answer::NotLetIn
    );

    let after = lets_in(&computer.trust, &computer.own, &computer.colleague);
    assert_eq!(after.answer_to(to_the_colleague, NOW), Answer::Open);
    let to_the_administrator = way(&computer.organisation, &administrator);
    assert_eq!(after.answer_to(to_the_administrator, NOW), Answer::NotLetIn);
}

#[test]
fn an_entry_ends_with_the_place_of_its_device_and_a_renewal_does_not_bring_it_back() {
    let computer = open_computer();
    let mut trust = lets_in(&computer.trust, &computer.own, &computer.colleague);
    let to = way(&computer.organisation, &computer.colleague);
    let after_the_place = START + 100 * DAY;
    assert_eq!(trust.answer_to(to, after_the_place), Answer::NotAMember);

    let renewal = computer.own.states(computer.organisation.id)(
        after_the_place,
        renew(&[&computer.colleague]),
    );
    trust.take(vec![renewal], after_the_place);
    assert_eq!(trust.list().devices(), []);
    assert_eq!(trust.answer_to(to, after_the_place), Answer::NotLetIn);

    let act = computer
        .own
        .acts(Widening::LetIn(computer.colleague.id()), number(6));
    let again = trust.after(&act, at(after_the_place)).unwrap();
    assert_eq!(again.answer_to(to, after_the_place), Answer::Open);
}

#[test]
fn the_entries_whose_place_ended_are_told() {
    let computer = open_computer();
    let mut trust = lets_in(&computer.trust, &computer.own, &computer.colleague);
    assert_eq!(trust.end_entries_without_a_place(NOW), []);
    assert_eq!(
        trust.end_entries_without_a_place(START + 100 * DAY),
        [computer.colleague.id()]
    );
    assert_eq!(trust.end_entries_without_a_place(START + 100 * DAY), []);
}

#[test]
fn a_device_removed_from_the_personal_group_is_refused_on_every_way() {
    let computer = open_computer();
    let mut trust = lets_in(&computer.trust, &computer.own, &computer.both);
    let by_the_organisation = way(&computer.organisation, &computer.both);
    assert_eq!(trust.answer_to(by_the_organisation, NOW), Answer::Open);
    let removal = computer.own.states(computer.personal.id)(NOW, remove(&computer.both));
    trust.take(vec![removal], NOW);
    for group in [&computer.personal, &computer.organisation] {
        assert_eq!(
            trust.answer_to(way(group, &computer.both), NOW),
            Answer::NotAMember
        );
    }
}

#[test]
fn a_device_removed_from_the_organisation_keeps_the_way_of_the_personal_group() {
    let computer = open_computer();
    let mut trust = lets_in(&computer.trust, &computer.own, &computer.colleague);
    for device in [&computer.both, &computer.colleague] {
        let removal = computer.own.states(computer.organisation.id)(NOW, remove(device));
        trust.take(vec![removal], NOW);
    }
    assert_eq!(
        trust.answer_to(way(&computer.personal, &computer.both), NOW),
        Answer::Open
    );
    assert_eq!(
        trust.answer_to(way(&computer.organisation, &computer.colleague), NOW),
        Answer::NotAMember
    );
}

#[test]
fn a_device_taken_off_the_list_opens_the_computer_when_another_way_is_left() {
    let computer = open_computer();
    let trust = lets_in(&computer.trust, &computer.own, &computer.both);
    let trust = lets_in(&trust, &computer.own, &computer.colleague);
    let taken_off =
        [&computer.both, &computer.colleague]
            .into_iter()
            .fold(trust, |trust, device| {
                let act = Act::Narrow(Narrowing::TakeOff(device.id()));
                trust.after(&act, at(NOW)).unwrap()
            });
    assert_eq!(
        taken_off.answer_to(way(&computer.personal, &computer.both), NOW),
        Answer::Open
    );
    assert_eq!(
        taken_off.answer_to(way(&computer.organisation, &computer.colleague), NOW),
        Answer::NotLetIn
    );
}

#[test]
fn a_computer_that_was_removed_takes_no_channel_of_that_group() {
    let own = Device::new(1, "집 맥북");
    let member = Device::new(2, "회사 맥");
    let mut group = Group::personal(&member);
    group.takes(&member)(START + 1, approve(&own));
    let mut trust = turns_it_on(&holds_a_group(&own, &group), &own);
    let to = way(&group, &member);
    assert_eq!(trust.answer_to(to, NOW), Answer::Open);
    trust.take(vec![member.states(group.id)(NOW, remove(&own))], NOW);
    assert_eq!(trust.answer_to(to, NOW), Answer::Nothing);
}

#[test]
fn a_computer_whose_own_place_ended_takes_no_channel_of_the_organisation_until_its_renewal() {
    let administrator = Device::new(4, "관리자 맥");
    let (own, colleague) = (Device::new(1, "집 맥북"), Device::new(2, "지수의 맥"));
    let mut group = Group::organisation(&administrator);
    group.takes(&administrator)(START + 1, approve(&own));
    group.takes(&administrator)(START + 50 * DAY, approve(&colleague));
    let turned_on = turns_it_on(&holds_a_group(&own, &group), &own);
    let mut trust = lets_in(&turned_on, &own, &colleague);
    let to = way(&group, &colleague);
    let after_the_own_place = START + 100 * DAY;
    assert_eq!(trust.answer_to(to, START + 60 * DAY), Answer::Open);
    assert_eq!(trust.answer_to(to, after_the_own_place), Answer::Nothing);

    let renewal = administrator.states(group.id)(after_the_own_place, renew(&[&own]));
    trust.take(vec![renewal], after_the_own_place);
    assert_eq!(trust.answer_to(to, after_the_own_place), Answer::Open);
}

#[test]
fn a_statement_that_a_device_may_not_go_on_without_closes_its_group_alone() {
    let mut computer = open_computer();
    let id = computer.personal.id;
    let to = way(&computer.personal, &computer.both);
    let offered = computer.own.states(id)(NOW, of_a_later_version(true));
    computer.trust.take(vec![offered], NOW);
    assert_eq!(computer.trust.answer_to(to, NOW), Answer::Open);

    let needed = computer.own.states(id)(NOW, of_a_later_version(false));
    computer.trust.take(vec![needed], NOW);
    assert_eq!(computer.trust.answer_to(to, NOW), Answer::Nothing);
    assert_eq!(
        computer
            .trust
            .answer_to(way(&computer.organisation, &computer.colleague), NOW),
        Answer::NotLetIn
    );
}

#[test]
fn an_entry_that_was_taken_off_does_not_count_when_it_is_written_back() {
    let computer = open_computer();
    let let_in = lets_in(&computer.trust, &computer.own, &computer.colleague);
    let entry = computer
        .own
        .acts(Widening::LetIn(computer.colleague.id()), number(5));
    let taken_off = let_in
        .after(
            &Act::Narrow(Narrowing::TakeOff(computer.colleague.id())),
            at(NOW),
        )
        .unwrap();
    let written_back = Files {
        list: [
            taken_off.files().list,
            with_its_length(&entry.to_bytes()).unwrap(),
        ]
        .concat(),
        ..taken_off.files()
    };
    let restored = Trust::restored(*computer.own.card.keys(), &written_back).unwrap();
    assert_eq!(restored.list().devices(), []);
    assert!(restored.list().is_open_to_others());
}

#[test]
fn a_device_that_another_program_wrote_into_the_files_does_not_count() {
    let computer = open_computer();
    let trust = lets_in(&computer.trust, &computer.own, &computer.colleague);
    let stranger = Device::new(9, "낯선 맥");
    let files = trust.files();
    let of_its_own_key = stranger.acts(Widening::LetIn(computer.both.id()), number(7));
    let approval = stranger.states(computer.personal.id)(NOW, approve(&stranger));
    let changed = Files {
        personal: files
            .personal
            .map(|record| [record, bytes_of_statements(&[approval])].concat()),
        list: [
            with_its_length(&of_its_own_key.to_bytes()).unwrap(),
            files.list,
        ]
        .concat(),
        ..files
    };
    assert_eq!(
        statements_in(changed.personal.as_ref().unwrap()).len(),
        computer.personal.record.count_of_statements() + 1
    );
    let restored = Trust::restored(*computer.own.card.keys(), &changed).unwrap();
    assert_eq!(restored.list().devices(), ids(&[&computer.colleague]));
    let record = restored.record_of(computer.personal.id).unwrap();
    assert!(!record.admits(stranger.id(), NOW));
    assert!(record.admits(computer.both.id(), NOW));
}
