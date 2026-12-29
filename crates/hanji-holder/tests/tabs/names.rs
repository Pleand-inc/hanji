#![cfg(test)]

use hanji_holder::tabs::{Reaction, Saving};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::TabChange;

use crate::holder::{
    FAMILY_OF_25_BYTES, Holder, LEFT_BY_THE_PERSON, opening_with, outcome_in, prompt, refused,
};
use crate::told_texts::ASKED;

fn names(holder: &mut Holder, tab: TabNumber, name: &str) -> Reaction {
    holder.asks(TabChange::Name {
        tab,
        name: name.to_owned(),
    })
}

fn sets_the_title(holder: &mut Holder, tab: TabNumber, title: &str) -> Reaction {
    let agent = holder.tab(tab).agent;
    holder.tabs.title_is(agent, title)
}

fn name_after_the_title(title: &str) -> String {
    let (mut holder, tab) = Holder::with_a_tab_of(opening_with("/opt/homebrew/bin/claude"));
    sets_the_title(&mut holder, tab.number, title);
    holder.name_of(tab.number)
}

fn holder_with_a_name_and_a_title() -> (Holder, TabNumber) {
    let (mut holder, tab) = Holder::with_a_tab();
    names(&mut holder, tab.number, "로그인");
    sets_the_title(&mut holder, tab.number, "Fix the login");
    (holder, tab.number)
}

fn name_of_80_characters_and_2_000_bytes() -> String {
    let name = FAMILY_OF_25_BYTES.repeat(80);
    assert_eq!(name.len(), 2_000);
    name
}

#[test]
fn the_name_is_the_title_of_the_agent_without_the_symbols_at_its_start() {
    for title in [
        "✳ Fix the login",
        "⠂ Fix the login",
        "✳\u{FE0F} Fix the login",
        "  Fix the login",
        "$+ Fix the login",
    ] {
        assert_eq!(name_after_the_title(title), "Fix the login", "{title}");
    }
}

#[test]
fn a_mark_at_the_start_of_a_title_that_is_no_symbol_stays() {
    for title in ["· Fix the login", "* Fix the login"] {
        assert_eq!(name_after_the_title(title), title);
    }
}

#[test]
fn a_symbol_inside_a_title_stays() {
    assert_eq!(name_after_the_title("✳ a + b ✳"), "a + b ✳");
}

#[test]
fn a_title_of_which_only_the_symbol_changes_changes_no_list() {
    let (mut holder, tab) = Holder::with_a_tab();
    let first = sets_the_title(&mut holder, tab.number, "✳ Fix the login");
    assert!(first.list_changed);
    assert_eq!(first.saving, Some(Saving::WithinASecond));
    let second = sets_the_title(&mut holder, tab.number, "⠂ Fix the login");
    assert_eq!(second, Reaction::default());
}

#[test]
fn a_tab_without_a_title_is_named_after_the_file_of_its_program() {
    for title in ["", "✳ ", "\u{200B}", "\u{2800}", "   ", "\u{3164} \u{FE0F}"] {
        assert_eq!(name_after_the_title(title), "claude", "{title:?}");
    }
}

#[test]
fn a_title_of_which_nothing_is_left_takes_the_one_before_away() {
    let (mut holder, tab) = Holder::with_a_tab();
    sets_the_title(&mut holder, tab.number, "Fix the login");
    sets_the_title(&mut holder, tab.number, "✳ ");
    assert_eq!(holder.name_of(tab.number), "claude");
}

#[test]
fn a_title_of_a_program_in_the_drawer_names_nothing() {
    let (mut holder, tab) = Holder::with_an_open_drawer();
    sets_the_title(&mut holder, tab.number, "Fix the login");
    let reaction = holder.tabs.title_is(tab.drawer.unwrap(), "vim");
    assert_eq!(reaction, Reaction::default());
    assert_eq!(holder.name_of(tab.number), "Fix the login");
}

#[test]
fn a_title_holds_until_the_next_program_sets_one() {
    let (mut holder, tab) = Holder::with_a_tab();
    sets_the_title(&mut holder, tab.number, "Fix the login");
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.starts(tab.agent);
    sets_the_title(&mut holder, tab.number, "");
    assert_eq!(holder.name_of(tab.number), "Fix the login");
    sets_the_title(&mut holder, tab.number, "Fix the login");
    sets_the_title(&mut holder, tab.number, "Write the tests");
    assert_eq!(holder.name_of(tab.number), "Write the tests");
}

#[test]
fn a_title_that_the_shell_set_before_the_agent_ran_names_nothing() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.ends(tab.agent, LEFT_BY_THE_PERSON);
    holder.asks_to_start(tab.agent);
    sets_the_title(&mut holder, tab.number, "zsh");
    holder.runs(tab.agent);
    sets_the_title(&mut holder, tab.number, "zsh");
    assert_eq!(holder.name_of(tab.number), "claude");
}

#[test]
fn a_given_name_stays_whatever_title_is_set() {
    let (mut holder, tab) = Holder::with_a_tab();
    let named = names(&mut holder, tab.number, "로그인");
    assert_eq!(outcome_in(&named), Outcome::Accepted);
    assert!(named.list_changed);
    assert_eq!(named.saving, Some(Saving::BeforeTheAnswers));
    assert!(!sets_the_title(&mut holder, tab.number, "Fix the login").list_changed);
    assert_eq!(holder.name_of(tab.number), "로그인");
}

#[test]
fn a_given_name_stays_whatever_is_asked_and_told() {
    let (mut holder, tab) = Holder::with_a_tab();
    names(&mut holder, tab.number, "로그인");
    let reported = holder.agent_reports_the_prompt(tab.agent, ("s1", prompt("결제를 고쳐 줘")));
    assert!(!reported.list_changed);
    assert_eq!(holder.name_of(tab.number), "로그인");
    let told = holder.program_tells(tab.agent, (Some("결제 고치기"), None));
    assert!(!told.list_changed);
    assert_eq!(told.saving, Some(Saving::WithinASecond));
    assert_eq!(holder.name_of(tab.number), "로그인");
}

#[test]
fn a_tab_whose_given_name_is_taken_away_is_named_after_its_asked_text() {
    let (mut holder, tab) = holder_with_a_name_and_a_title();
    let agent = holder.tab(tab).agent;
    holder.program_tells(agent, (Some(ASKED), None));
    names(&mut holder, tab, "");
    assert_eq!(holder.name_of(tab), ASKED);
}

#[test]
fn an_asked_text_names_a_tab_before_its_title_until_it_is_taken_away() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.program_tells(tab.agent, (Some(ASKED), None));
    let titled = sets_the_title(&mut holder, tab.number, "✳ Fix the login");
    assert!(!titled.list_changed);
    assert_eq!(holder.name_of(tab.number), ASKED);
    holder.program_tells(tab.agent, (Some(""), None));
    assert_eq!(holder.name_of(tab.number), "Fix the login");
}

#[test]
fn a_symbol_at_the_start_of_an_asked_text_stays() {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.program_tells(tab.agent, (Some("+ 버튼 고치기"), None));
    assert_eq!(holder.name_of(tab.number), "+ 버튼 고치기");
}

#[test]
fn a_given_name_goes_when_the_person_gives_another() {
    let (mut holder, tab) = holder_with_a_name_and_a_title();
    names(&mut holder, tab, "결제");
    assert_eq!(holder.name_of(tab), "결제");
}

#[test]
fn a_name_that_shows_as_nothing_takes_the_given_name_away() {
    for name in ["", "   ", "\u{200B}", "\u{2800}", "\u{3164} \u{FE0F}"] {
        let (mut holder, tab) = holder_with_a_name_and_a_title();
        names(&mut holder, tab, name);
        assert_eq!(holder.name_of(tab), "Fix the login", "{name:?}");
    }
}

#[test]
fn a_name_that_is_too_long_is_refused() {
    for name in ["가".repeat(81), name_of_80_characters_and_2_000_bytes()] {
        let (mut holder, tab) = holder_with_a_name_and_a_title();
        let reaction = names(&mut holder, tab, &name);
        assert_eq!(outcome_in(&reaction), refused(Refusal::NameTooLong));
        assert_eq!(holder.name_of(tab), "로그인");
    }
}

#[test]
fn a_name_of_80_characters_as_a_reader_counts_them_is_taken() {
    let (mut holder, tab) = holder_with_a_name_and_a_title();
    let name = FAMILY_OF_25_BYTES.repeat(30) + &"가".repeat(50);
    names(&mut holder, tab, &name);
    assert_eq!(holder.name_of(tab), name);
}

#[test]
fn a_title_is_cut_after_80_characters() {
    assert_eq!(name_after_the_title(&"a".repeat(200)), "a".repeat(80));
}

#[test]
fn a_title_is_cut_at_the_last_whole_character_within_1_024_bytes() {
    assert_eq!(
        name_after_the_title(&format!("a{}", FAMILY_OF_25_BYTES.repeat(79))),
        format!("a{}", FAMILY_OF_25_BYTES.repeat(40))
    );
}

#[test]
fn hidden_characters_are_taken_out_of_a_title_and_of_a_given_name() {
    for hidden in [
        '\u{202E}', '\u{2066}', '\u{0001}', '\n', '\r', '\u{0085}', '\u{2028}', '\u{2029}',
        '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{2069}',
    ] {
        let text = format!("abc{hidden}def");
        assert_eq!(name_after_the_title(&text), "abcdef", "{hidden:?}");
        let (mut holder, tab) = Holder::with_a_tab();
        names(&mut holder, tab.number, &text);
        assert_eq!(holder.name_of(tab.number), "abcdef", "{hidden:?}");
    }
}

#[test]
fn a_name_that_is_too_long_only_with_its_hidden_characters_is_taken_without_them() {
    let letters = "a".repeat(80);
    let text = "\u{202E}a".repeat(80);
    assert_eq!(name_after_the_title(&text), letters);
    let (mut holder, tab) = Holder::with_a_tab();
    let named = names(&mut holder, tab.number, &text);
    assert_eq!(outcome_in(&named), Outcome::Accepted);
    assert_eq!(holder.name_of(tab.number), letters);
}

#[test]
fn a_character_that_joins_an_emoji_stays_in_a_name() {
    let (mut holder, tab) = Holder::with_a_tab();
    names(&mut holder, tab.number, FAMILY_OF_25_BYTES);
    assert_eq!(holder.name_of(tab.number), FAMILY_OF_25_BYTES);
}
