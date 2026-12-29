#![cfg(test)]

use hanji_window::kept_text::{KeptText, Part, Typed};
use hanji_window::said::Said;

fn part(start: usize, end: usize) -> Part {
    Part { start, end }
}

fn writes(kept: &mut KeptText, (start, end): (usize, usize), text: &str) {
    kept.replace(part(start, end), text.encode_utf16().collect());
}

fn text(text: &str) -> Said {
    Said::Text(text.to_owned())
}

fn composition(text: &str) -> Said {
    Said::Composition(text.to_owned())
}

fn begun_with(letters: &str) -> KeptText {
    let mut kept = KeptText::default();
    kept.begin_a_composition();
    writes(&mut kept, (0, 0), letters);
    assert_eq!(kept.take_what_was_typed().said, [composition(letters)]);
    kept
}

fn all_of(kept: &KeptText) -> String {
    String::from_utf16_lossy(&kept.units_in(part(0, usize::MAX)))
}

#[test]
fn a_syllable_in_work_is_told_as_it_grows_and_is_no_text() {
    let mut kept = begun_with("ㅎ");
    for syllable in ["하", "한"] {
        writes(&mut kept, (0, 1), syllable);
        kept.select(part(0, 1));
        assert_eq!(kept.take_what_was_typed().said, [composition(syllable)]);
    }
}

#[test]
fn a_syllable_that_did_not_change_is_told_once() {
    let mut kept = begun_with("하");
    kept.select(part(0, 1));
    assert_eq!(
        kept.take_what_was_typed(),
        Typed {
            selection: part(0, 1),
            ..Typed::default()
        }
    );
}

#[test]
fn a_finished_syllable_is_told_as_a_text_and_forgotten() {
    let mut kept = begun_with("한");
    kept.complete_the_composition();
    let typed = kept.take_what_was_typed();
    assert_eq!(typed.said, [text("한"), composition("")]);
    assert_eq!((typed.forgotten, typed.selection), (1, part(0, 0)));
    assert_eq!(all_of(&kept), "");
    assert_eq!(kept.take_what_was_typed(), Typed::default());
}

#[test]
fn a_last_letter_that_moves_to_the_next_syllable_leaves_the_first_as_a_text() {
    let mut kept = begun_with("한");
    writes(&mut kept, (0, 1), "하");
    kept.complete_the_composition();
    kept.begin_a_composition();
    writes(&mut kept, (1, 1), "나");
    kept.select(part(1, 2));

    let typed = kept.take_what_was_typed();
    assert_eq!(typed.said, [text("하"), composition("나")]);
    assert_eq!((typed.forgotten, typed.selection), (1, part(0, 1)));

    writes(&mut kept, (0, 1), "난");
    kept.complete_the_composition();
    let typed = kept.take_what_was_typed();
    assert_eq!(typed.said, [text("난"), composition("")]);
}

#[test]
fn a_next_syllable_that_looks_like_the_one_before_it_is_told_again() {
    let mut kept = begun_with("ㅋ");
    kept.complete_the_composition();
    kept.begin_a_composition();
    writes(&mut kept, (1, 1), "ㅋ");
    let typed = kept.take_what_was_typed();
    assert_eq!(typed.said, [text("ㅋ"), composition("ㅋ")]);
}

#[test]
fn a_composition_that_was_taken_back_leaves_no_text() {
    let mut kept = begun_with("ㅇ");
    writes(&mut kept, (0, 1), "");
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed().said, [composition("")]);
}

#[test]
fn a_syllable_for_which_a_hanja_is_chosen_stays_in_work_until_the_choice() {
    let mut kept = begun_with("한");
    kept.select(part(1, 1));
    kept.complete_the_composition();
    kept.begin_a_composition();
    kept.select(part(0, 1));
    assert_eq!(kept.take_what_was_typed().said, Vec::new());

    writes(&mut kept, (0, 1), "漢");
    kept.complete_the_composition();
    let typed = kept.take_what_was_typed();
    assert_eq!(typed.said, [text("漢"), composition("")]);
}

#[test]
fn nothing_is_finished_while_a_new_composition_has_no_place_yet() {
    let mut kept = begun_with("한");
    kept.complete_the_composition();
    kept.begin_a_composition();
    let typed = kept.take_what_was_typed();
    assert_eq!((typed.said, typed.forgotten), (Vec::new(), 0));
}

#[test]
fn a_composition_of_several_letters_is_changed_in_its_middle() {
    let mut kept = begun_with("にほ");
    writes(&mut kept, (2, 2), "ん");
    assert_eq!(kept.take_what_was_typed().said, [composition("にほん")]);
    writes(&mut kept, (0, 2), "日");
    assert_eq!(kept.take_what_was_typed().said, [composition("日ん")]);
}

#[test]
fn a_text_without_a_composition_is_told_at_once() {
    let mut kept = KeptText::default();
    writes(&mut kept, (0, 0), "😀");
    let typed = kept.take_what_was_typed();
    assert_eq!((typed.said, typed.forgotten), (vec![text("😀")], 2));
}

#[test]
fn a_composition_that_the_program_ends_is_a_text_once() {
    let mut kept = begun_with("한");
    let typed = kept.end_the_composition();
    assert_eq!(typed.said, [text("한"), composition("")]);
    assert_eq!(typed.forgotten, 1);
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), Typed::default());
    assert_eq!(kept.end_the_composition(), Typed::default());
}

#[test]
fn a_part_outside_the_text_is_cut_to_the_text() {
    let mut kept = KeptText::default();
    kept.begin_a_composition();
    writes(&mut kept, (4, 9), "가");
    kept.select(part(3, 1));
    assert_eq!(kept.selection(), part(1, 1));
    assert_eq!(kept.units_in(part(5, 8)), Vec::<u16>::new());
    assert_eq!(all_of(&kept), "가");
}
