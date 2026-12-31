#![cfg(test)]

use hanji_holder::tabs::Saving;
use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::Tab;

use crate::holder::{
    Holder, LEFT_BY_THE_PERSON, PLACE_OF_A_NEW_TAB, PROGRAM, claude_that_can_resume, outcome_in,
    prompt, prompt_in, refused, secret_of,
};

pub const ASKED: &str = "로그인 고치기";
pub const PLACE: &str = "fix-login";
const BOTH: (Option<&str>, Option<&str>) = (Some(ASKED), Some(PLACE));

pub fn holder_with_told_texts() -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.program_tells(tab.agent, BOTH);
    (holder, tab)
}

fn holder_with_a_request_in_the_shop() -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab();
    let request = prompt_in("/work/shop", "로그인을 고쳐 줘");
    holder.agent_reports_the_prompt(tab.agent, ("s1", request));
    (holder, tab)
}

#[test]
fn a_new_tab_has_no_asked_text_and_the_place_of_its_folder() {
    let (holder, tab) = Holder::with_a_tab();
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, [PROGRAM, PLACE_OF_A_NEW_TAB]);
}

#[test]
fn both_texts_are_told_at_once_and_shown_and_saved() {
    let (mut holder, tab) = Holder::with_a_tab();
    let reaction = holder.program_tells(tab.agent, BOTH);
    assert!(reaction.list_changed);
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
}

#[test]
fn a_text_that_is_told_alone_leaves_the_other() {
    let (mut holder, tab) = holder_with_told_texts();
    holder.program_tells(tab.agent, (None, Some("fix-login-again")));
    let after_the_place = holder.name_and_place_of(tab.number);
    assert_eq!(after_the_place, [ASKED, "fix-login-again"]);
    holder.program_tells(tab.agent, (Some("결제 고치기"), None));
    let after_both = holder.name_and_place_of(tab.number);
    assert_eq!(after_both, ["결제 고치기", "fix-login-again"]);
}

#[test]
fn a_telling_that_names_no_text_changes_nothing() {
    let (mut holder, tab) = holder_with_told_texts();
    let reaction = holder.program_tells(tab.agent, (None, None));
    assert!(!reaction.list_changed);
    assert_eq!(reaction.saving, None);
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
}

#[test]
fn an_empty_text_takes_the_told_one_away_and_leaves_the_other() {
    let (mut holder, tab) = holder_with_told_texts();
    holder.program_tells(tab.agent, (Some(""), None));
    assert_eq!(holder.name_and_place_of(tab.number), [PROGRAM, PLACE]);
    let (mut holder, tab) = holder_with_told_texts();
    holder.program_tells(tab.agent, (None, Some("")));
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, [ASKED, PLACE_OF_A_NEW_TAB]);
}

#[test]
fn a_secret_tells_the_texts_of_the_tab_of_its_own_terminal_alone() {
    let (mut holder, first) = Holder::with_a_tab();
    let second = holder.opens(claude_that_can_resume());
    let agent_of_the_second = holder.tab(second).agent;
    holder.program_tells(agent_of_the_second, (Some(ASKED), None));
    assert_eq!(holder.name_of(second), ASKED);
    assert_eq!(holder.name_of(first.number), PROGRAM);
}

#[test]
fn a_telling_with_a_wrong_secret_or_that_of_an_earlier_start_is_refused() {
    let (mut holder, tab) = holder_with_told_texts();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    let new_secret = "a new secret".to_owned();
    holder.tabs.begun(tab.agent, Some(new_secret));
    for secret in ["made up", &secret_of(tab.agent)] {
        let others = (Some("결제 고치기"), Some("payment"));
        let reaction = holder.is_told_the_texts(secret, others);
        assert_eq!(outcome_in(&reaction), refused(Refusal::TellRefused));
        assert!(!reaction.list_changed);
        assert_eq!(reaction.saving, None);
        assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
    }
}

#[test]
fn a_telling_that_comes_after_the_agent_ended_is_taken() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.program_tells(tab.agent, (None, Some(PLACE)));
    assert_eq!(holder.name_and_place_of(tab.number), [PROGRAM, PLACE]);
}

#[test]
fn an_agent_that_is_started_again_leaves_the_told_texts() {
    let (mut holder, tab) = holder_with_told_texts();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
}

#[test]
fn a_prompt_that_comes_after_told_texts_does_not_show() {
    let (mut holder, tab) = holder_with_told_texts();
    let request = prompt_in("/work/shop", "테스트를 돌려 줘");
    let reaction = holder.agent_reports_the_prompt(tab.agent, ("s2", request));
    assert!(!reaction.list_changed);
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
}

#[test]
fn a_told_place_text_leaves_the_asked_text_of_a_prompt() {
    let (mut holder, tab) = holder_with_a_request_in_the_shop();
    holder.program_tells(tab.agent, (None, Some(PLACE)));
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, ["로그인을 고쳐 줘", PLACE]);
}

#[test]
fn a_told_asked_text_leaves_the_place_text_to_the_prompts() {
    let (mut holder, tab) = holder_with_a_request_in_the_shop();
    holder.program_tells(tab.agent, (Some(ASKED), None));
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, "shop"]);
    let further = prompt_in("/work/fix-login", "테스트도 써 줘");
    holder.agent_reports_the_prompt(tab.agent, ("s1", further));
    assert_eq!(holder.name_and_place_of(tab.number), [ASKED, PLACE]);
}

#[test]
fn the_texts_of_a_prompt_show_when_the_told_ones_are_taken_away() {
    let (mut holder, tab) = holder_with_told_texts();
    let request = prompt_in("/work/shop", "테스트를 돌려 줘");
    holder.agent_reports_the_prompt(tab.agent, ("s1", request));
    holder.program_tells(tab.agent, (Some(""), None));
    let after_the_first = holder.name_and_place_of(tab.number);
    assert_eq!(after_the_first, ["테스트를 돌려 줘", PLACE]);
    holder.program_tells(tab.agent, (None, Some("")));
    let after_the_second = holder.name_and_place_of(tab.number);
    assert_eq!(after_the_second, ["테스트를 돌려 줘", "shop"]);
}

#[test]
fn a_tab_comes_back_with_its_told_texts_and_with_those_of_a_prompt() {
    let (mut holder, tab) = holder_with_told_texts();
    let request = prompt_in("/work/shop", "테스트를 돌려 줘");
    holder.agent_reports_the_prompt(tab.agent, ("s1", request));
    let mut next = holder.next_holder();
    let tab = next.tab(tab.number);
    assert_eq!(next.name_and_place_of(tab.number), [ASKED, PLACE]);
    next.starts(tab.agent);
    next.program_tells(tab.agent, (Some(""), Some("")));
    let texts = next.name_and_place_of(tab.number);
    assert_eq!(texts, ["테스트를 돌려 줘", "shop"]);
}

#[test]
fn the_session_of_the_last_request_comes_back_with_its_tab() {
    for (session_before, session_after, asked) in [
        (None, "s1", "로그인을 고쳐 줘"),
        (Some("s2"), "s2", "결제를 고쳐 줘"),
    ] {
        let (mut holder, tab) = Holder::with_a_tab();
        let request = prompt("로그인을 고쳐 줘");
        holder.agent_reports_the_prompt(tab.agent, ("s1", request));
        if let Some(session) = session_before {
            holder.agent_reports_the_session(tab.agent, session);
        }
        let mut next = holder.next_holder();
        let agent = next.tab(tab.number).agent;
        next.starts(agent);
        let request = prompt("결제를 고쳐 줘");
        next.agent_reports_the_prompt(agent, (session_after, request));
        assert_eq!(next.name_of(tab.number), asked);
    }
}
