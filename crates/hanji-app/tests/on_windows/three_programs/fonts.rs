#![cfg(test)]

use std::fs;

use super::person::{CMD, Person};
use super::picture::{Picture, Rgb};
use super::places::{rows_of_text, shows_a_notice};
use crate::stage::wait_until;

const E: u16 = 0x12;

fn words_of_cmd_at_its_start(picture: &Picture) -> Vec<Vec<Rgb>> {
    rows_of_text(picture, 0..2)
}

#[test]
fn without_a_described_family_the_text_is_in_cascadia_mono_and_no_notice_is_shown() {
    let mut person = Person::at_the_keyboard("font-of-the-first-start");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.until_the_shown_tab_is(0);
    let first_picture = person.picture_at_rest();
    assert!(!shows_a_notice(&first_picture));
    let at_the_start = words_of_cmd_at_its_start(&first_picture);

    let uses = |family: &str| {
        let line = format!("set font-families \"{family}\"");
        person.stage.runs_cmd_with_the_lines(&line);
    };
    uses("Consolas");
    person.until_the_window_shows("the text in Consolas", |picture| {
        words_of_cmd_at_its_start(picture) != at_the_start
    });
    uses("Cascadia Mono");
    person.until_the_window_shows("the text as at the start", |picture| {
        words_of_cmd_at_its_start(picture) == at_the_start
    });
}

#[test]
fn a_family_that_a_key_chooses_is_kept_with_malgun_gothic_and_no_notice_is_shown() {
    let mut person = Person::at_the_keyboard("chosen-family");
    person
        .stage
        .runs_cmd_with_the_lines("bind cmd+e use-font-family Consolas");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    let before = words_of_cmd_at_its_start(&person.picture_at_rest());

    person.strikes_with(CMD, E);

    person.until_the_window_shows("the text in Consolas", |picture| {
        words_of_cmd_at_its_start(picture) != before
    });
    assert!(!shows_a_notice(&person.picture_at_rest()));
    let kept = person.stage.room.at(r"roaming\hanji\settings.scm");
    wait_until("the kept families", || {
        fs::read_to_string(&kept).is_ok_and(|text| text.contains("\"Consolas\" \"Malgun Gothic\""))
    });
}
