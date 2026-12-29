#![cfg(test)]

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifiers};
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
    assert_eq!(kept.take_what_was_typed(), [composition(letters)]);
    kept
}

fn finished_with(letters: &str) -> KeptText {
    let mut kept = begun_with(letters);
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [text(letters), composition("")]);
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
        assert_eq!(kept.take_what_was_typed(), [composition(syllable)]);
    }
}

#[test]
fn a_syllable_that_did_not_change_is_told_once() {
    let mut kept = begun_with("하");
    kept.select(part(0, 1));
    assert_eq!(kept.take_what_was_typed(), []);
}

#[test]
fn a_finished_syllable_is_told_once_and_kept_until_it_is_forgotten() {
    let mut kept = finished_with("한");
    assert_eq!(kept.take_what_was_typed(), []);
    assert_eq!(
        (all_of(&kept), kept.selection()),
        ("한".to_owned(), part(1, 1))
    );

    let typed = kept.forget_what_is_finished();
    assert_eq!((typed.said, typed.forgotten), (Vec::new(), 1));
    assert_eq!(
        (all_of(&kept), kept.selection()),
        (String::new(), part(0, 0))
    );
    assert_eq!(kept.forget_what_is_finished(), Typed::default());
}

fn with_the_next_syllable(mut kept: KeptText, [finished, next]: [&str; 2]) -> KeptText {
    let end = kept.units_in(part(0, usize::MAX)).len();
    kept.complete_the_composition();
    kept.begin_a_composition();
    writes(&mut kept, (end, end), next);
    assert_eq!(
        kept.take_what_was_typed(),
        [text(finished), composition(next)]
    );
    kept
}

#[test]
fn a_last_letter_that_moves_to_the_next_syllable_leaves_the_first_as_a_text() {
    let mut kept = begun_with("한");
    writes(&mut kept, (0, 1), "하");
    let mut kept = with_the_next_syllable(kept, ["하", "나"]);
    writes(&mut kept, (1, 2), "난");
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [text("난"), composition("")]);
}

#[test]
fn nothing_is_forgotten_while_a_syllable_is_in_work() {
    let mut kept = with_the_next_syllable(begun_with("한"), ["한", "구"]);
    assert_eq!(kept.forget_what_is_finished(), Typed::default());
    assert_eq!(all_of(&kept), "한구");
}

fn backspace_struck() -> [Said; 2] {
    [KeyPhase::Press, KeyPhase::Release].map(|phase| {
        Said::Key(Key {
            phase,
            code: 0x33,
            modifiers: Modifiers::default(),
            text: String::new(),
            letters: Letters {
                given: String::new(),
                without_modifiers: String::new(),
                with_shift: String::new(),
                with_command: String::new(),
            },
        })
    })
}

#[test]
fn a_composition_that_takes_a_sent_word_in_takes_it_back_with_backspace() {
    let mut kept = with_the_next_syllable(begun_with("한"), ["한", "국"]);
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [text("국"), composition("")]);
    kept.begin_a_composition();
    kept.select(part(0, 2));
    let [press, release] = backspace_struck();
    let twice = [press.clone(), release.clone(), press, release];
    let mut expected = twice.to_vec();
    expected.push(composition("한국"));
    assert_eq!(kept.take_what_was_typed(), expected);

    writes(&mut kept, (0, 2), "韓國");
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [text("韓國"), composition("")]);
}

#[test]
fn the_choice_takes_back_the_sent_syllables_that_the_list_is_for_and_no_other() {
    for (list, choice, sent_ones_of_the_list) in [((1, 3), "寒國", 1), ((0, 3), "羅韓國", 2)] {
        let kept = with_the_next_syllable(begun_with("나"), ["나", "한"]);
        let mut kept = with_the_next_syllable(kept, ["한", "국"]);
        kept.complete_the_composition();
        kept.begin_a_composition();
        kept.select(part(list.0, list.1));
        writes(&mut kept, list, choice);
        kept.complete_the_composition();
        let mut expected = Vec::new();
        for _ in 0..sent_ones_of_the_list {
            expected.extend(backspace_struck());
        }
        expected.push(text(choice));
        expected.push(composition(""));
        assert_eq!(kept.take_what_was_typed(), expected);
    }
}

#[test]
fn a_sent_syllable_that_is_replaced_without_a_look_in_between_is_taken_back() {
    let mut kept = finished_with("하나");
    kept.begin_a_composition();
    writes(&mut kept, (1, 2), "難");
    kept.complete_the_composition();
    let [press, release] = backspace_struck();
    assert_eq!(kept.take_what_was_typed(), [press, release, text("難")]);
}

#[test]
fn a_character_of_two_halves_is_taken_back_with_one_backspace() {
    for (sent, other) in [("𠮷", "가"), ("😀", "😃")] {
        let mut kept = finished_with(sent);
        writes(&mut kept, (0, 2), other);
        let [press, release] = backspace_struck();
        assert_eq!(kept.take_what_was_typed(), [press, release, text(other)]);
    }
}

#[test]
fn a_next_syllable_that_looks_like_the_one_before_it_is_told_again() {
    let mut kept = begun_with("ㅋ");
    kept.complete_the_composition();
    kept.begin_a_composition();
    writes(&mut kept, (1, 1), "ㅋ");
    assert_eq!(kept.take_what_was_typed(), [text("ㅋ"), composition("ㅋ")]);
}

#[test]
fn a_syllable_that_loses_its_letters_is_told_as_it_shrinks_and_leaves_no_text() {
    let mut kept = begun_with("안");
    for left in ["아", "ㅇ"] {
        writes(&mut kept, (0, 1), left);
        assert_eq!(kept.take_what_was_typed(), [composition(left)]);
    }
    writes(&mut kept, (0, 1), "");
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [composition("")]);
}

#[test]
fn a_syllable_for_which_a_hanja_is_chosen_stays_in_work_until_the_choice() {
    let mut kept = begun_with("한");
    kept.select(part(1, 1));
    kept.complete_the_composition();
    kept.begin_a_composition();
    kept.select(part(0, 1));
    assert_eq!(kept.take_what_was_typed(), []);

    writes(&mut kept, (0, 1), "漢");
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), [text("漢"), composition("")]);
}

#[test]
fn nothing_is_finished_while_a_new_composition_has_no_place_yet() {
    let mut kept = begun_with("한");
    kept.complete_the_composition();
    kept.begin_a_composition();
    assert_eq!(kept.take_what_was_typed(), []);
    assert_eq!(kept.forget_what_is_finished(), Typed::default());
}

#[test]
fn a_composition_of_several_letters_is_changed_in_its_middle() {
    let mut kept = begun_with("にほ");
    writes(&mut kept, (2, 2), "ん");
    assert_eq!(kept.take_what_was_typed(), [composition("にほん")]);
    writes(&mut kept, (0, 2), "日");
    assert_eq!(kept.take_what_was_typed(), [composition("日ん")]);
}

#[test]
fn a_text_without_a_composition_is_told_at_once() {
    let mut kept = KeptText::default();
    writes(&mut kept, (0, 0), "😀");
    assert_eq!(kept.take_what_was_typed(), [text("😀")]);
    assert_eq!(kept.forget_what_is_finished().forgotten, 2);
}

#[test]
fn a_composition_that_the_program_ends_is_a_text_once() {
    let mut kept = begun_with("한");
    let typed = kept.end_the_composition();
    assert_eq!(typed.said, [text("한"), composition("")]);
    assert_eq!(typed.forgotten, 1);
    kept.complete_the_composition();
    assert_eq!(kept.take_what_was_typed(), []);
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
