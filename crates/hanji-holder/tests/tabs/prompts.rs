#![cfg(test)]

use hanji_holder::tabs::Saving;
use hanji_protocol::answer::Refusal;
use hanji_protocol::tabs::{Opening, Tab};

use crate::holder::{
    HOME, Holder, LEFT_BY_THE_PERSON, PROGRAM, claude_that_can_resume, outcome_in, prompt,
    prompt_in, refused, secret_of,
};

const REQUEST: &str = "로그인을 고쳐 줘";
const FURTHER_REQUEST: &str = "테스트도 써 줘";

fn asked_after(prompts: &[(&str, &str)]) -> String {
    let (mut holder, tab) = Holder::with_a_tab();
    for (session, text) in prompts {
        holder.agent_reports_the_prompt(tab.agent, (session, prompt(text)));
    }
    holder.name_of(tab.number)
}

fn holder_with_a_request_in(folder: &str) -> (Holder, Tab) {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.agent_reports_the_prompt(tab.agent, ("s1", prompt_in(folder, REQUEST)));
    (holder, tab)
}

fn place_after((folder_before, folder): (&str, &str), text: &str) -> String {
    let (mut holder, tab) = holder_with_a_request_in(folder_before);
    holder.agent_reports_the_prompt(tab.agent, ("s1", prompt_in(folder, text)));
    assert_eq!(holder.name_of(tab.number), REQUEST);
    holder.tab(tab.number).place
}

#[test]
fn the_first_request_names_the_tab_and_is_shown_and_saved() {
    let (mut holder, tab) = Holder::with_a_tab();
    let reaction = holder.agent_reports_the_prompt(tab.agent, ("s1", prompt(REQUEST)));
    assert!(reaction.list_changed);
    assert_eq!(reaction.saving, Some(Saving::WithinASecond));
    assert_eq!(holder.name_of(tab.number), REQUEST);
    assert_eq!(holder.session_of(tab.number).as_deref(), Some("s1"));
}

#[test]
fn a_further_request_of_the_session_changes_no_asked_text() {
    let asked = asked_after(&[("s1", REQUEST), ("s1", FURTHER_REQUEST)]);
    assert_eq!(asked, REQUEST);
}

#[test]
fn the_first_request_of_another_session_gives_the_asked_text() {
    let (mut holder, tab) = holder_with_a_request_in("/work/shop");
    holder.agent_reports_the_session(tab.agent, "s2");
    assert_eq!(holder.name_of(tab.number), REQUEST);
    holder.agent_reports_the_prompt(tab.agent, ("s2", prompt("결제를 고쳐 줘")));
    assert_eq!(holder.name_of(tab.number), "결제를 고쳐 줘");
}

#[test]
fn a_request_after_the_person_went_back_to_an_earlier_session_gives_the_asked_text() {
    let asked = asked_after(&[
        ("s1", REQUEST),
        ("s2", "결제를 고쳐 줘"),
        ("s1", "로그인 화면도 봐 줘"),
    ]);
    assert_eq!(asked, "로그인 화면도 봐 줘");
}

#[test]
fn a_command_gives_no_asked_text_and_leaves_it_to_the_next_request() {
    for command in ["/model", "/fix 로그인", "\n/model"] {
        assert_eq!(asked_after(&[("s1", command)]), PROGRAM, "{command:?}");
        let after_the_next = asked_after(&[("s1", command), ("s1", FURTHER_REQUEST)]);
        assert_eq!(after_the_next, FURTHER_REQUEST, "{command:?}");
    }
}

#[test]
fn a_command_that_is_the_first_prompt_of_another_session_leaves_the_asked_text() {
    assert_eq!(asked_after(&[("s1", REQUEST), ("s2", "/model")]), REQUEST);
}

#[test]
fn a_prompt_that_begins_with_the_path_of_a_file_is_a_request() {
    let with_a_path = "/work/shot.png 이 화면을 고쳐 줘";
    assert_eq!(asked_after(&[("s1", with_a_path)]), with_a_path);
}

#[test]
fn a_prompt_that_shows_as_nothing_leaves_the_asked_text_to_the_next_request() {
    assert_eq!(asked_after(&[("s1", "\u{200B}"), ("s1", REQUEST)]), REQUEST);
}

#[test]
fn an_agent_that_is_started_again_leaves_the_texts_of_a_prompt() {
    let (mut holder, tab) = holder_with_a_request_in("/work/fix-login");
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, [REQUEST, "fix-login"]);
}

#[test]
fn a_report_that_is_refused_changes_no_text() {
    let (mut holder, tab) = holder_with_a_request_in("/work/fix-login");
    for (secret, session) in [("made up", "s2"), (&secret_of(tab.agent), "--continue")] {
        let other = prompt_in("/work/payment", "결제를 고쳐 줘");
        let reaction = holder.is_told_the_prompt((secret, session), Some(other));
        assert_eq!(outcome_in(&reaction), refused(Refusal::SessionRefused));
        assert!(!reaction.list_changed);
        assert_eq!(reaction.saving, None);
        let texts = holder.name_and_place_of(tab.number);
        assert_eq!(texts, [REQUEST, "fix-login"], "{session}");
    }
}

#[test]
fn a_request_in_english_gives_both_texts_as_the_person_wrote_them() {
    let (mut holder, tab) = Holder::with_a_tab();
    let asked_in_english = prompt_in("/work/fix-login", "Fix the login");
    holder.agent_reports_the_prompt(tab.agent, ("s1", asked_in_english));
    assert_eq!(holder.name_of(tab.number), "Fix the login");
    assert_eq!(holder.tab(tab.number).place, "fix-login");
}

#[test]
fn the_place_text_is_the_last_part_of_the_folder_of_a_prompt() {
    let (holder, tab) = holder_with_a_request_in("/work/fix-login");
    assert_eq!(holder.tab(tab.number).place, "fix-login");
}

#[test]
fn a_new_tab_has_the_last_part_of_its_folder_as_its_place_text() {
    for (folder, place) in [
        ("~/work/shop", "shop"),
        ("/work/fix-login/", "fix-login"),
        (HOME, ""),
        ("~", ""),
        ("~/", ""),
        ("/", ""),
    ] {
        let (holder, tab) = Holder::with_a_tab_of(Opening {
            folder: folder.to_owned(),
            ..claude_that_can_resume()
        });
        let texts = holder.name_and_place_of(tab.number);
        assert_eq!(texts, [PROGRAM, place], "{folder}");
    }
}

#[test]
fn a_prompt_in_the_home_folder_empties_the_place_text_of_a_new_tab_for_good() {
    let (mut holder, tab) = Holder::with_a_tab();
    let request = prompt_in(HOME, "로그인을 고쳐 줘");
    holder.agent_reports_the_prompt(tab.agent, ("s1", request));
    assert_eq!(holder.tab(tab.number).place, "");
    assert_eq!(holder.next_holder().tabs.list()[0].place, "");
}

#[test]
fn the_home_folder_gives_no_place_text() {
    let (holder, tab) = holder_with_a_request_in(HOME);
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, [REQUEST, ""]);
}

#[test]
fn each_further_prompt_moves_the_place_text_to_its_folder() {
    let in_the_home = format!("{HOME}/work/fix-login");
    for (folders, text, place) in [
        ((HOME, in_the_home.as_str()), FURTHER_REQUEST, "fix-login"),
        (
            ("/work/shop", "/work/worktrees/fix-login"),
            FURTHER_REQUEST,
            "fix-login",
        ),
        (
            ("/work/shop", "/work/worktrees/fix-login"),
            "/model",
            "fix-login",
        ),
        (("/work/shop", "/"), FURTHER_REQUEST, ""),
        (("/work/shop", HOME), FURTHER_REQUEST, ""),
    ] {
        assert_eq!(place_after(folders, text), place, "{folders:?} {text}");
    }
}

#[test]
fn a_report_without_a_prompt_or_without_a_folder_leaves_the_place_text() {
    let (mut holder, tab) = holder_with_a_request_in("/work/shop");
    holder.agent_reports_the_session(tab.agent, "s2");
    assert_eq!(holder.tab(tab.number).place, "shop");
    holder.agent_reports_the_prompt(tab.agent, ("s2", prompt("결제를 고쳐 줘")));
    let texts = holder.name_and_place_of(tab.number);
    assert_eq!(texts, ["결제를 고쳐 줘", "shop"]);
}
