#![cfg(test)]

use hanji_protocol::answer::{Outcome, Refusal, WouldStop};
use hanji_protocol::deciding_record::record_that_decides;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};

use crate::holder::{Holder, blocked, outcome_in, record, refused};

fn decided(records: &[StatusRecord]) -> Option<(Status, Option<BlockedBy>)> {
    record_that_decides(records).map(|record| (record.status, record.kind))
}

#[test]
fn a_helper_that_waits_decides_with_its_kind_and_its_message() {
    let main = StatusRecord {
        message: Some("테스트 실행".to_owned()),
        ..record(None, Status::Working, 1)
    };
    let helper = StatusRecord {
        message: Some("파일 삭제".to_owned()),
        ..blocked(Some("task/1"), BlockedBy::Permission, 2)
    };
    assert_eq!(record_that_decides(&[main, helper.clone()]), Some(&helper));
}

#[test]
fn of_two_helpers_that_wait_the_one_that_reported_last_decides() {
    let main = record(None, Status::Working, 1);
    let first = blocked(Some("a"), BlockedBy::Question, 2);
    let last = blocked(Some("b"), BlockedBy::Auth, 3);
    for records in [
        [main.clone(), first.clone(), last.clone()],
        [last, first, main],
    ] {
        assert_eq!(
            decided(&records),
            Some((Status::Blocked, Some(BlockedBy::Auth)))
        );
    }
}

#[test]
fn an_agent_that_waits_decides_before_a_helper_that_waits() {
    let records = [
        blocked(None, BlockedBy::Question, 1),
        blocked(Some("a"), BlockedBy::Permission, 2),
    ];
    assert_eq!(
        decided(&records),
        Some((Status::Blocked, Some(BlockedBy::Question)))
    );
}

#[test]
fn a_helper_alone_gives_no_status() {
    assert_eq!(decided(&[record(Some("a"), Status::Working, 1)]), None);
}

#[test]
fn a_helper_that_fails_decides_nothing() {
    let records = [
        record(None, Status::Working, 1),
        record(Some("a"), Status::Error, 2),
    ];
    assert_eq!(decided(&records), Some((Status::Working, None)));
}

#[test]
fn a_program_in_the_drawer_gives_the_tab_no_status() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    holder.reports(tab.agent, &[record(None, Status::Idle, 1)]);
    holder.reports(tab.drawer.unwrap(), &[record(None, Status::Working, 1)]);
    let reaction = holder.asks(TabChange::Close {
        tab: tab.number,
        is_confirmed: false,
    });
    assert_eq!(outcome_in(&reaction), Outcome::Accepted);
}

#[test]
fn an_agent_that_took_its_report_back_has_no_status() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.reports(tab.agent, &[record(None, Status::Idle, 1)]);
    holder.reports(tab.agent, &[]);
    let reaction = holder.asks(TabChange::Close {
        tab: tab.number,
        is_confirmed: false,
    });
    assert_eq!(
        outcome_in(&reaction),
        refused(Refusal::NeedsConfirmation(WouldStop::TheAgent))
    );
}
