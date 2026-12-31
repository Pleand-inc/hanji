#![cfg(test)]

use hanji_protocol::answer::Refusal;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::tabs::{Opening, Tab};
use hanji_protocol::terminal::{BlockedBy, Status, StatusRecord};

use crate::holder::{
    Holder, KILLED, LEFT_BY_THE_PERSON, blocked, claude_that_can_resume, opening_with, record,
};

type Taken = Result<TerminalNumber, Refusal>;

fn idle_with_a_session(opening: Opening) -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab_of(opening);
    holder.agent_reports_the_session(tab.agent, "s1");
    is_idle(&mut holder, tab.agent);
    (holder, tab)
}

fn is_idle(holder: &mut Holder, agent: TerminalNumber) {
    holder.reports(agent, &[record(None, Status::Idle, 1)]);
}

fn taken_for(session: &str, holder: &Holder) -> Taken {
    holder.tabs.terminal_that_takes_a_text_for(session)
}

fn taken_from_an_agent_with(records: &[StatusRecord]) -> (Taken, TerminalNumber) {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.agent_reports_the_session(tab.agent, "s1");
    holder.reports(tab.agent, records);
    (taken_for("s1", &holder), tab.agent)
}

#[test]
fn a_session_that_no_agent_reported_or_of_another_form_is_unknown() {
    let (holder, _) = idle_with_a_session(claude_that_can_resume());
    let too_long = "s".repeat(200_000);
    for session in ["s2", "", "--continue", &too_long] {
        assert_eq!(taken_for(session, &holder), Err(Refusal::SessionUnknown));
    }
}

#[test]
fn a_text_is_taken_for_the_session_that_the_agent_reported_last() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    assert_eq!(taken_for("s1", &holder), Ok(tab.agent));
    holder.agent_reports_the_session(tab.agent, "s2");
    assert_eq!(taken_for("s1", &holder), Err(Refusal::SessionUnknown));
    assert_eq!(taken_for("s2", &holder), Ok(tab.agent));
}

#[test]
fn a_text_is_taken_for_a_conversation_that_holds_nothing_yet() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    holder.agent_begins_the_conversation(tab.agent, "s2");
    assert_eq!(taken_for("s1", &holder), Err(Refusal::SessionUnknown));
    assert_eq!(taken_for("s2", &holder), Ok(tab.agent));
}

#[test]
fn a_conversation_that_holds_nothing_yet_goes_to_the_tab_that_reported_it_last() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    holder.agent_begins_the_conversation(tab.agent, "s2");
    let other = holder.opens(claude_that_can_resume());
    let agent_of_the_other = holder.tab(other).agent;
    is_idle(&mut holder, agent_of_the_other);
    holder.agent_begins_the_conversation(agent_of_the_other, "s2");
    assert_eq!(taken_for("s2", &holder), Ok(agent_of_the_other));
}

#[test]
fn a_new_start_of_the_agent_forgets_the_conversation_that_held_nothing() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    holder.agent_begins_the_conversation(tab.agent, "s2");
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    assert_eq!(taken_for("s2", &holder), Err(Refusal::SessionUnknown));
}

#[test]
fn a_text_goes_to_the_tab_that_has_the_session_now() {
    let (mut holder, _) = idle_with_a_session(claude_that_can_resume());
    let other = holder.opens(claude_that_can_resume());
    let agent_of_the_other = holder.tab(other).agent;
    is_idle(&mut holder, agent_of_the_other);
    holder.agent_reports_the_session(agent_of_the_other, "s1");
    assert_eq!(taken_for("s1", &holder), Ok(agent_of_the_other));
}

#[test]
fn a_session_that_the_agent_did_not_report_since_its_start_is_unknown() {
    let (mut holder, tab) = idle_with_a_session(opening_with("claude"));
    holder.ends(tab.agent, KILLED);
    holder.starts(tab.agent);
    is_idle(&mut holder, tab.agent);
    assert_eq!(holder.session_of(tab.number).as_deref(), Some("s1"));
    assert_eq!(taken_for("s1", &holder), Err(Refusal::SessionUnknown));
    holder.agent_reports_the_session(tab.agent, "s1");
    assert_eq!(taken_for("s1", &holder), Ok(tab.agent));
}

#[test]
fn a_session_that_is_reported_before_the_program_is_told_to_run_counts() {
    let (mut holder, tab) = idle_with_a_session(opening_with("claude"));
    holder.ends(tab.agent, KILLED);
    holder.asks_to_start(tab.agent);
    holder
        .tabs
        .begun(tab.agent, Some("a new secret".to_owned()));
    holder.is_told_the_session("a new secret", "s1");
    holder.runs(tab.agent);
    is_idle(&mut holder, tab.agent);
    assert_eq!(taken_for("s1", &holder), Ok(tab.agent));
}

#[test]
fn an_agent_that_ended_is_off_or_starts_does_not_run() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, KILLED);
    assert_eq!(taken_for("s1", &holder), Err(Refusal::NotRunning));
    let mut next = holder.next_holder();
    assert_eq!(taken_for("s1", &next), Err(Refusal::NotRunning));
    let agent = next.tabs.list()[0].agent;
    next.asks_to_start(agent);
    assert_eq!(taken_for("s1", &next), Err(Refusal::NotRunning));
}

#[test]
fn the_session_of_an_agent_that_the_person_left_is_unknown() {
    let (mut holder, tab) = idle_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    assert_eq!(taken_for("s1", &holder), Err(Refusal::SessionUnknown));
}

#[test]
fn an_agent_without_a_status_takes_no_text() {
    let (taken, _) = taken_from_an_agent_with(&[]);
    assert_eq!(taken, Err(Refusal::StatusMissing));
}

#[test]
fn an_agent_that_waits_takes_no_text_whatever_it_waits_for() {
    let without_a_kind = record(None, Status::Blocked, 1);
    let kinds = [BlockedBy::Permission, BlockedBy::Question, BlockedBy::Auth];
    for waiting in kinds
        .map(|kind| blocked(None, kind, 1))
        .into_iter()
        .chain([without_a_kind])
    {
        let (taken, _) = taken_from_an_agent_with(std::slice::from_ref(&waiting));
        assert_eq!(taken, Err(Refusal::AgentBlocked), "{waiting:?}");
    }
}

#[test]
fn an_agent_whose_helper_waits_takes_no_text() {
    let (taken, _) = taken_from_an_agent_with(&[
        record(None, Status::Working, 1),
        blocked(Some("task/1"), BlockedBy::Permission, 2),
    ]);
    assert_eq!(taken, Err(Refusal::AgentBlocked));
}

#[test]
fn an_agent_with_each_other_status_takes_a_text() {
    for status in [Status::Idle, Status::Working, Status::Done, Status::Error] {
        let (taken, agent) = taken_from_an_agent_with(&[record(None, status, 1)]);
        assert_eq!(taken, Ok(agent), "{status:?}");
    }
}
