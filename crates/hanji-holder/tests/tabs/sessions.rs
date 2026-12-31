#![cfg(test)]

use std::time::Duration;

use hanji_holder::programs::End;
use hanji_holder::tabs::{Saving, StartFailure};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::tabs::{Opening, Tab};
use hanji_protocol::terminal::State;

use crate::holder::{
    FAILED, Holder, KILLED, LEFT_BY_THE_PERSON, claude_that_can_resume, command, opening_with,
    outcome_in, prompt, refused, secret_of,
};

const LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER: Duration = Duration::from_secs(5);

fn holder_with_a_session(opening: Opening) -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab_of(opening);
    holder.agent_reports_the_session(tab.agent, "s1");
    (holder, tab)
}

fn off_with_a_session(opening: Opening) -> (Holder, Tab) {
    let next = holder_with_a_session(opening).0.next_holder();
    let tab = next.tabs.list()[0].clone();
    (next, tab)
}

fn session(tab: &Tab, holder: &Holder) -> Option<String> {
    holder.session_of(tab.number)
}

#[test]
fn the_session_is_the_one_that_was_reported_last() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let reaction = holder.is_told_the_session(&secret_of(tab.agent), "s2");
    assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s2"));
}

#[test]
fn a_conversation_that_holds_nothing_yet_is_not_continued() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let reaction = holder.is_told_the_prompt((&secret_of(tab.agent), "s2"), None);
    assert_eq!(outcome_in(&reaction), Outcome::Accepted);
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(session(&tab, &holder), None);
    let mut next = holder.next_holder();
    let agent = next.tabs.list()[0].agent;
    assert_eq!(next.starts(agent), "claude");
}

#[test]
fn the_first_prompt_of_a_conversation_gives_the_tab_its_session() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.agent_begins_the_conversation(tab.agent, "s1");
    assert_eq!(session(&tab, &holder), None);
    holder.agent_reports_the_prompt(tab.agent, ("s1", prompt("로그인을 고쳐 줘")));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_conversation_that_holds_nothing_yet_changes_no_other_tab() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let other = holder.opens(claude_that_can_resume());
    holder.agent_begins_the_conversation(holder.tab(other).agent, "s2");
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_conversation_that_got_a_prompt_before_its_start_was_reported_is_continued() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.agent_reports_the_prompt(tab.agent, ("s1", prompt("로그인을 고쳐 줘")));
    holder.agent_begins_the_conversation(tab.agent, "s1");
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_new_conversation_that_is_reported_with_the_secret_of_no_agent_changes_nothing() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let reaction = holder.is_told_the_prompt(("of-no-agent", "s2"), None);
    assert_eq!(outcome_in(&reaction), refused(Refusal::SessionRefused));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_new_conversation_of_an_agent_that_was_killed_is_not_continued() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, KILLED);
    holder.agent_begins_the_conversation(tab.agent, "s2");
    assert_eq!(session(&tab, &holder), None);
}

#[test]
fn an_agent_that_was_left_in_a_new_conversation_is_not_continued() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.agent_begins_the_conversation(tab.agent, "s2");
    holder.is_told_to_end();
    assert_eq!(session(&tab, &holder), None);
}

#[test]
fn a_secret_that_no_agent_has_changes_nothing() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let reaction = holder.is_told_the_session("made up", "s2");
    assert_eq!(outcome_in(&reaction), refused(Refusal::SessionRefused));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_secret_names_the_tab_of_its_own_terminal_alone() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let other = holder.opens(claude_that_can_resume());
    let agent_of_the_other = holder.tab(other).agent;
    holder.agent_reports_the_session(agent_of_the_other, "s2");
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
    assert_eq!(holder.session_of(other).as_deref(), Some("s2"));
}

#[test]
fn the_secret_of_an_earlier_start_is_refused() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    holder
        .tabs
        .begun(tab.agent, Some("a new secret".to_owned()));
    holder.is_told_the_session("a new secret", "s2");
    let reaction = holder.is_told_the_session(&secret_of(tab.agent), "s1");
    assert_eq!(outcome_in(&reaction), refused(Refusal::SessionRefused));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s2"));
}

#[test]
fn a_report_that_comes_after_a_signal_ended_the_agent_is_taken() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, KILLED);
    holder.agent_reports_the_session(tab.agent, "s2");
    assert_eq!(session(&tab, &holder).as_deref(), Some("s2"));
}

#[test]
fn a_report_that_comes_after_the_person_left_the_agent_continues_nothing() {
    let without_a_session = Holder::with_a_tab();
    for (mut holder, tab) in [
        holder_with_a_session(claude_that_can_resume()),
        without_a_session,
    ] {
        holder.ends(tab.agent, LEFT_BY_THE_PERSON);
        let reaction = holder.is_told_the_session(&secret_of(tab.agent), "s2");
        assert_eq!(outcome_in(&reaction), Outcome::Accepted);
        assert_eq!(reaction.saving, None);
        assert_eq!(session(&tab, &holder), None);
        assert_eq!(holder.starts(tab.agent), "claude");
    }
}

#[test]
fn a_report_after_the_person_left_the_agent_counts_when_the_holder_ends_shortly_after() {
    for (from_the_end_of_the_agent, continued) in [
        (LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER, Some("s2")),
        (
            LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER + Duration::from_secs(1),
            None,
        ),
    ] {
        let (mut holder, tab) = Holder::with_a_tab();
        holder.ends(tab.agent, LEFT_BY_THE_PERSON);
        holder.now += from_the_end_of_the_agent;
        holder.agent_reports_the_session(tab.agent, "s2");
        holder.is_told_to_end();
        assert_eq!(session(&tab, &holder).as_deref(), continued);
    }
}

#[test]
fn a_report_after_the_holder_was_told_to_end_continues_no_agent_that_was_left_long_before() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.now += LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER + Duration::from_secs(1);
    holder.is_told_to_end();
    holder.agent_reports_the_session(tab.agent, "s2");
    assert_eq!(session(&tab, &holder), None);
}

#[test]
fn a_session_of_another_form_is_refused() {
    let too_long = "a".repeat(129);
    for text in [
        "",
        too_long.as_str(),
        "s 2",
        "--dangerously-skip-permissions",
        "세션",
        "s/2",
    ] {
        let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
        let reaction = holder.is_told_the_session(&secret_of(tab.agent), text);
        assert_eq!(outcome_in(&reaction), refused(Refusal::SessionRefused));
        assert_eq!(reaction.saving, None);
        assert_eq!(session(&tab, &holder).as_deref(), Some("s1"), "{text}");
    }
}

#[test]
fn a_session_of_128_letters_digits_and_marks_is_taken() {
    let (mut holder, tab) = Holder::with_a_tab();
    let text = format!("aZ0-_{}", "b".repeat(123));
    holder.agent_reports_the_session(tab.agent, &text);
    assert_eq!(session(&tab, &holder), Some(text));
}

#[test]
fn an_agent_with_a_session_runs_the_resume_command() {
    let (mut holder, tab) = off_with_a_session(claude_that_can_resume());
    assert_eq!(holder.starts(tab.agent), "claude --resume s1");
}

#[test]
fn the_session_stands_in_each_place_of_the_resume_command() {
    let (mut holder, tab) = off_with_a_session(Opening {
        resume: Some(command("agent --log={session}.log --resume {session}")),
        ..opening_with("agent")
    });
    assert_eq!(holder.starts(tab.agent), "agent --log=s1.log --resume s1");
}

#[test]
fn an_agent_without_a_session_or_a_resume_command_runs_the_start_command() {
    let without_a_session = Holder::with_a_tab().0.next_holder();
    let (without_a_resume_command, _) = off_with_a_session(opening_with("claude"));
    for mut holder in [without_a_session, without_a_resume_command] {
        let agent = holder.tabs.list()[0].agent;
        assert_eq!(holder.starts(agent), "claude");
    }
}

#[test]
fn a_start_command_leaves_the_session_with_the_tab() {
    let (mut holder, tab) = off_with_a_session(opening_with("claude"));
    holder.starts(tab.agent);
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn a_session_that_cannot_be_continued_is_tried_once() {
    let (mut holder, tab) = off_with_a_session(claude_that_can_resume());
    holder.starts(tab.agent);
    assert_eq!(session(&tab, &holder), None);
    holder.ends(tab.agent, FAILED);
    assert!(matches!(
        holder.tabs.state_of(tab.agent),
        Some(State::Ended(_))
    ));
    assert_eq!(holder.starts(tab.agent), "claude");
}

#[test]
fn a_start_that_fails_leaves_the_session_with_the_tab() {
    let (mut holder, tab) = off_with_a_session(claude_that_can_resume());
    holder.asks_to_start(tab.agent);
    holder.fails_to_start(tab.agent, StartFailure::StartTimedOut);
    assert_eq!(holder.starts(tab.agent), "claude --resume s1");
}

#[test]
fn a_session_that_was_continued_and_reported_is_continued_again() {
    let (mut holder, tab) = off_with_a_session(claude_that_can_resume());
    holder.starts(tab.agent);
    holder.agent_reports_the_session(tab.agent, "s1");
    let mut next = holder.next_holder();
    let agent = next.tabs.list()[0].agent;
    assert_eq!(next.starts(agent), "claude --resume s1");
}

#[test]
fn a_session_that_is_reported_before_the_start_was_told_stays() {
    let (mut holder, tab) = off_with_a_session(claude_that_can_resume());
    holder.asks_to_start(tab.agent);
    holder.tabs.begun(tab.agent, Some(secret_of(tab.agent)));
    holder.agent_reports_the_session(tab.agent, "s1");
    holder.runs(tab.agent);
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn an_agent_that_the_person_left_is_not_continued() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    let reaction = holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(session(&tab, &holder), None);
    assert_eq!(holder.starts(tab.agent), "claude");
}

#[test]
fn an_agent_that_failed_or_was_killed_is_continued() {
    for end in [FAILED, KILLED] {
        let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
        holder.ends(tab.agent, end);
        assert_eq!(holder.starts(tab.agent), "claude --resume s1");
    }
}

#[test]
fn an_agent_that_ended_shortly_before_the_holder_keeps_its_session() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.now += LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER;
    let reaction = holder.is_told_to_end();
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(session(&tab, &holder).as_deref(), Some("s1"));
}

#[test]
fn an_agent_that_ended_long_before_the_holder_has_no_session() {
    let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.now += LONGEST_FROM_AN_END_TO_THAT_OF_THE_HOLDER + Duration::from_secs(1);
    let reaction = holder.is_told_to_end();
    assert_eq!(reaction.saving, None);
    assert_eq!(session(&tab, &holder), None);
}

#[test]
fn an_end_after_the_holder_was_told_to_end_changes_no_record() {
    for end in [LEFT_BY_THE_PERSON, FAILED, End::Signal(1)] {
        let (mut holder, tab) = holder_with_a_session(claude_that_can_resume());
        holder.opens_the_drawer(tab.number);
        let before = holder.tabs.records(Vec::new());
        holder.is_told_to_end();
        assert_eq!(holder.ends(tab.agent, end).saving, None);
        assert_eq!(holder.tabs.records(Vec::new()), before);
    }
}

#[test]
fn a_session_that_a_tab_reports_is_taken_from_the_others() {
    let (mut holder, first) = holder_with_a_session(claude_that_can_resume());
    let second = holder.opens(claude_that_can_resume());
    let agent = holder.tab(second).agent;
    holder.agent_reports_the_session(agent, "s2");
    holder.agent_reports_the_session(agent, "s1");
    assert_eq!(session(&first, &holder), None);
    let mut next = holder.next_holder();
    let agents: Vec<_> = next.tabs.list().iter().map(|tab| tab.agent).collect();
    assert_eq!(next.starts(agents[0]), "claude");
    assert_eq!(next.starts(agents[1]), "claude --resume s1");
}

#[test]
fn a_report_of_an_agent_that_the_person_left_takes_the_session_from_the_others_too() {
    let (mut holder, first) = holder_with_a_session(claude_that_can_resume());
    let second = holder.opens(claude_that_can_resume());
    let agent = holder.tab(second).agent;
    holder.ends(agent, LEFT_BY_THE_PERSON);
    let reaction = holder.is_told_the_session(&secret_of(agent), "s1");
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(session(&first, &holder), None);
}

#[test]
fn a_session_that_another_tab_took_does_not_come_back_at_the_end_of_the_holder() {
    let (mut holder, first) = holder_with_a_session(claude_that_can_resume());
    holder.ends(first.agent, LEFT_BY_THE_PERSON);
    let second = holder.opens(claude_that_can_resume());
    let agent = holder.tab(second).agent;
    holder.agent_reports_the_session(agent, "s1");
    holder.is_told_to_end();
    assert_eq!(session(&first, &holder), None);
    assert_eq!(holder.session_of(second).as_deref(), Some("s1"));
}
