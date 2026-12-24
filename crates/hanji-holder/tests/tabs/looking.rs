#![cfg(test)]

use std::time::Duration;

use hanji_holder::tabs::ConnectionNumber;
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};
use hanji_protocol::viewer::Looking;

use crate::holder::{
    FAILED, Holder, LEFT_BY_THE_PERSON, OTHER_VIEWER, VIEWER, blocked, claude_that_can_resume,
    record,
};

const SECOND: Duration = Duration::from_secs(1);
const LESS_THAN_A_SECOND: Duration = Duration::from_millis(999);

fn holder_with_a_done() -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.reports(tab.agent, &[record(None, Status::Done, 1)]);
    (holder, tab)
}

fn is_seen(holder: &Holder, tab: &Tab) -> bool {
    holder.tab(tab.number).last_report_was_seen
}

#[test]
fn a_done_is_seen_after_a_second_in_a_window_in_front() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    assert_eq!(holder.tabs.wakes_at(), Some(holder.now + SECOND));
    assert!(!holder.time_passes(LESS_THAN_A_SECOND).list_changed);
    assert!(!is_seen(&holder, &tab));
    let rest = SECOND.checked_sub(LESS_THAN_A_SECOND).unwrap();
    assert!(holder.time_passes(rest).list_changed);
    assert!(is_seen(&holder, &tab));
    assert_eq!(holder.tabs.wakes_at(), None);
}

#[test]
fn a_done_that_was_passed_twice_is_not_seen() {
    let (mut holder, tab) = holder_with_a_done();
    let other = holder.opens(claude_that_can_resume());
    let passing = Duration::from_millis(600);
    for shown in [tab.number, other, tab.number, other] {
        holder.viewer_shows(Some(shown), true);
        assert!(!holder.time_passes(passing).list_changed);
    }
    assert!(!is_seen(&holder, &tab));
}

#[test]
fn a_second_that_is_over_counts_when_the_viewer_goes_on_before_the_holder_woke() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.now += SECOND;
    assert!(holder.viewer_shows(None, true).list_changed);
    assert!(is_seen(&holder, &tab));
}

#[test]
fn a_window_that_is_not_in_front_sees_nothing() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), false);
    assert!(!holder.time_passes(SECOND * 10).list_changed);
    holder.viewer_shows(Some(tab.number), true);
    assert!(!holder.time_passes(SECOND / 2).list_changed);
    holder.viewer_shows(Some(tab.number), false);
    assert!(!holder.time_passes(SECOND * 10).list_changed);
    assert!(!is_seen(&holder, &tab));
}

#[test]
fn a_viewer_that_left_sees_nothing() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.now += SECOND / 2;
    assert!(!holder.tabs.viewer_left(VIEWER, holder.now).list_changed);
    assert!(!holder.time_passes(SECOND * 10).list_changed);
    assert!(!is_seen(&holder, &tab));
}

fn a_look_of_a_minute_at(tab: &Tab, (holder, viewers): (&mut Holder, &[ConnectionNumber])) {
    for viewer in viewers {
        let message = Looking {
            tab: Some(tab.number),
            is_in_front: true,
        };
        holder.is_told_what_is_looked_at_by(*viewer, message);
    }
    holder.time_passes(SECOND * 60);
}

#[test]
fn a_done_that_came_after_the_last_frame_of_the_device_that_was_cut_off_is_not_seen() {
    let (mut holder, tab) = Holder::with_a_tab();
    a_look_of_a_minute_at(&tab, (&mut holder, &[VIEWER]));
    let last_frame = holder.now;
    holder.time_passes(SECOND * 10);
    holder.reports(tab.agent, &[record(None, Status::Done, 1)]);
    assert!(is_seen(&holder, &tab));
    holder.time_passes(SECOND * 35);
    let moments = (last_frame, holder.now);
    let reaction = holder.tabs.viewer_was_cut_off(VIEWER, moments);
    assert!(reaction.list_changed);
    assert!(!is_seen(&holder, &tab));
    assert!(!holder.time_passes(SECOND * 60).list_changed);
    assert!(!is_seen(&holder, &tab));
}

#[test]
fn a_done_that_somebody_else_saw_stays_seen_when_a_device_is_cut_off() {
    for the_other_goes_on_looking in [true, false] {
        let (mut holder, tab) = Holder::with_a_tab();
        a_look_of_a_minute_at(&tab, (&mut holder, &[VIEWER, OTHER_VIEWER]));
        let last_frame = holder.now;
        holder.time_passes(SECOND * 10);
        holder.reports(tab.agent, &[record(None, Status::Done, 1)]);
        if !the_other_goes_on_looking {
            let left = holder.tabs.viewer_left(OTHER_VIEWER, holder.now);
            assert!(!left.list_changed);
        }
        holder.time_passes(SECOND * 35);
        let moments = (last_frame, holder.now);
        let reaction = holder.tabs.viewer_was_cut_off(VIEWER, moments);
        assert!(!reaction.list_changed);
        assert!(is_seen(&holder, &tab));
    }
}

#[test]
fn a_done_that_came_before_the_last_frame_of_the_device_that_was_cut_off_stays_seen() {
    let (mut holder, tab) = holder_with_a_done();
    a_look_of_a_minute_at(&tab, (&mut holder, &[VIEWER]));
    let last_frame = holder.now;
    holder.time_passes(SECOND * 45);
    let moments = (last_frame, holder.now);
    let reaction = holder.tabs.viewer_was_cut_off(VIEWER, moments);
    assert!(!reaction.list_changed);
    assert!(is_seen(&holder, &tab));
}

#[test]
fn a_viewer_that_goes_from_tab_to_tab_breaks_no_look_of_another() {
    let (mut holder, tab) = holder_with_a_done();
    let other = holder.opens(claude_that_can_resume());
    holder.viewer_shows(Some(tab.number), true);
    for shown in [other, tab.number, other, tab.number] {
        let message = Looking {
            tab: Some(shown),
            is_in_front: true,
        };
        holder.now += SECOND / 4;
        holder.is_told_what_is_looked_at_by(OTHER_VIEWER, message);
    }
    assert!(is_seen(&holder, &tab));
}

#[test]
fn a_look_that_is_told_again_goes_on() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.time_passes(SECOND / 2);
    holder.viewer_shows(Some(tab.number), true);
    assert!(holder.time_passes(SECOND / 2).list_changed);
}

#[test]
fn a_done_of_a_tab_that_is_looked_at_is_seen_at_once() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.viewer_shows(Some(tab.number), true);
    holder.time_passes(SECOND * 60);
    assert!(
        holder
            .reports(tab.agent, &[record(None, Status::Done, 1)])
            .list_changed
    );
    assert!(is_seen(&holder, &tab));
}

#[test]
fn a_tab_that_waits_is_never_seen() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.reports(tab.agent, &[blocked(None, BlockedBy::Question, 1)]);
    holder.viewer_shows(Some(tab.number), true);
    assert!(!holder.time_passes(SECOND * 10).list_changed);
    assert!(!is_seen(&holder, &tab));
}

#[test]
fn a_done_after_a_done_stays_seen_and_one_after_other_work_is_new() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.time_passes(SECOND);
    holder.viewer_shows(None, true);

    let repeated = StatusRecord {
        message: Some("요약".to_owned()),
        count_at_the_last_report: 2,
        ..record(None, Status::Done, 1)
    };
    assert!(!holder.reports(tab.agent, &[repeated]).list_changed);
    assert!(is_seen(&holder, &tab));

    holder.reports(tab.agent, &[record(None, Status::Working, 3)]);
    holder.reports(tab.agent, &[record(None, Status::Done, 4)]);
    assert!(!is_seen(&holder, &tab));
}

#[test]
fn a_seen_done_stays_seen_after_a_helper_waited() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.time_passes(SECOND);
    let done = record(None, Status::Done, 1);
    let helper = blocked(Some("a"), BlockedBy::Permission, 2);
    holder.reports(tab.agent, &[done.clone(), helper]);
    holder.reports(tab.agent, &[done]);
    assert!(is_seen(&holder, &tab));
}

#[test]
fn a_result_of_an_agent_that_ended_is_not_seen_until_its_tab_was_looked_at() {
    for (status, end) in [(Status::Done, LEFT_BY_THE_PERSON), (Status::Error, FAILED)] {
        let (mut holder, tab) = Holder::with_a_tab();
        let records = [record(None, status, 1)];
        holder.reports(tab.agent, &records);
        holder.ends(tab.agent, end);
        holder.reports(tab.agent, &records);
        assert!(!is_seen(&holder, &tab));
        holder.viewer_shows(Some(tab.number), true);
        assert!(holder.time_passes(SECOND).list_changed);
        assert!(is_seen(&holder, &tab));
    }
}

#[test]
fn an_agent_that_is_started_again_has_no_result_of_the_one_before() {
    let (mut holder, tab) = holder_with_a_done();
    holder.viewer_shows(Some(tab.number), true);
    holder.time_passes(SECOND);
    holder.viewer_shows(None, true);
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    holder.reports(tab.agent, &[record(None, Status::Done, 1)]);
    assert!(!is_seen(&holder, &tab));
}
