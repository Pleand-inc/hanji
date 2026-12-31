#![cfg(test)]

use crate::holder::{FAMILY_OF_25_BYTES, Holder, PLACE_OF_A_NEW_TAB, PROGRAM, prompt_in};
use crate::told_texts::{ASKED, PLACE, holder_with_told_texts};

fn kept_of_told(asked: &str, place: &str) -> [String; 2] {
    let (mut holder, tab) = Holder::with_a_tab();
    holder.program_tells(tab.agent, (Some(asked), Some(place)));
    holder.name_and_place_of(tab.number)
}

fn kept_of_a_prompt(text: &str, last_part_of_the_folder: &str) -> [String; 2] {
    let (mut holder, tab) = Holder::with_a_tab();
    let folder = format!("/work/{last_part_of_the_folder}");
    holder.agent_reports_the_prompt(tab.agent, ("s1", prompt_in(&folder, text)));
    holder.name_and_place_of(tab.number)
}

#[test]
fn the_first_of_several_lines_is_kept() {
    let told = kept_of_told("로그인 고치기\n결제 고치기", "fix-login\nshop");
    assert_eq!(told, [ASKED, PLACE]);
    let of_a_prompt = kept_of_a_prompt("로그인을 고쳐 줘\n테스트도 써 줘", PLACE);
    assert_eq!(of_a_prompt, ["로그인을 고쳐 줘", PLACE]);
}

#[test]
fn each_character_that_breaks_a_line_ends_the_line_that_is_kept() {
    for line_break in [
        '\n', '\u{000B}', '\u{000C}', '\r', '\u{0085}', '\u{2028}', '\u{2029}',
    ] {
        let two_lines = format!("abc{line_break}def");
        let kept = kept_of_told(&two_lines, &two_lines);
        assert_eq!(kept, ["abc", "abc"], "{line_break:?}");
    }
}

#[test]
fn lines_that_show_nothing_before_a_text_are_passed_over() {
    let told = kept_of_told("\n   \n로그인 고치기", "\n   \nfix-login");
    assert_eq!(told, [ASKED, PLACE]);
    let of_a_prompt = kept_of_a_prompt("\n\n로그인을 고쳐 줘", "\nfix-login");
    assert_eq!(of_a_prompt, ["로그인을 고쳐 줘", PLACE]);
    let after_a_hidden_character = kept_of_told("\u{202E}\n로그인 고치기", PLACE);
    assert_eq!(after_a_hidden_character, [ASKED, PLACE]);
}

#[test]
fn a_told_text_that_shows_as_nothing_counts_as_empty() {
    for nothing in ["\n\n", "\u{200B}", "\u{2800}", "   "] {
        let (mut holder, tab) = holder_with_told_texts();
        holder.program_tells(tab.agent, (Some(nothing), Some(nothing)));
        let texts = holder.name_and_place_of(tab.number);
        assert_eq!(texts, [PROGRAM, PLACE_OF_A_NEW_TAB], "{nothing:?}");
    }
}

#[test]
fn a_text_that_shows_nothing_in_its_first_80_characters_counts_as_empty() {
    let late = format!("{}abc", " ".repeat(80));
    let texts = kept_of_told(&late, &late);
    assert_eq!(texts, [PROGRAM, PLACE_OF_A_NEW_TAB]);
}

#[test]
fn a_text_is_cut_after_80_characters() {
    let letters = "a".repeat(200);
    let kept = "a".repeat(80);
    assert_eq!(kept_of_told(&letters, &letters), [kept.as_str(), &kept]);
    let of_a_prompt = kept_of_a_prompt(&letters, &letters);
    assert_eq!(of_a_prompt, [kept.as_str(), &kept]);
}

#[test]
fn a_text_is_cut_at_the_last_whole_character_within_1_024_bytes() {
    let long = FAMILY_OF_25_BYTES.repeat(80);
    let kept = FAMILY_OF_25_BYTES.repeat(40);
    assert_eq!(long.len(), 2_000);
    assert_eq!(kept_of_told(&long, &long), [kept.as_str(), &kept]);
}

#[test]
fn hidden_characters_are_taken_out_of_a_text() {
    for hidden in ['\u{202E}', '\u{2066}', '\u{0001}'] {
        let text = format!("abc{hidden}def");
        let told = kept_of_told(&text, &text);
        assert_eq!(told, ["abcdef", "abcdef"], "{hidden:?}");
        let of_a_prompt = kept_of_a_prompt(&text, &text);
        assert_eq!(of_a_prompt, ["abcdef", "abcdef"], "{hidden:?}");
    }
}

#[test]
fn a_text_that_is_too_long_only_with_its_hidden_characters_is_kept_whole_without_them() {
    let letters = "a".repeat(80);
    let text = "\u{202E}a".repeat(80);
    assert_eq!(kept_of_told(&text, &text), [letters.as_str(), &letters]);
    let of_a_prompt = kept_of_a_prompt(&text, &text);
    assert_eq!(of_a_prompt, [letters.as_str(), &letters]);
}
