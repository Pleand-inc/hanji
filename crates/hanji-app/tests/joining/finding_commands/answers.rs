#![cfg(test)]

use hanji_configuration::pipe::picture::{Item, Picture, TextLook};
use hanji_configuration::pipe::shape::{Area, Size};

use super::palette::{
    COUNT_OF_THE_DEFAULT_COMMANDS, answer, every_command, opened_over,
    press_the_key_of_the_palette, runs, text_of_the_field, write,
};
use crate::as_shipped::middle_of;
use crate::drawn::{last_picture, pictures};
use crate::pressed_keys::{BACKSPACE, ENTER, ESCAPE, command, named};
use crate::world::{World, tabs};

const MOST_LETTERS_SAID: usize = 200;
const WIDTH_OF_56_COLUMNS: f32 = 404.6;
const SENTENCE_OF_A_MISSPELLED_NAME: &str = "2번째 글자: 모르는 이름이에요: slect-tab";
const NEAREST_NAME: &str = "비슷한 이름: select-tab";

fn labels_of(picture: &Picture) -> impl Iterator<Item = (&str, TextLook, Area)> {
    picture.items.iter().filter_map(|item| {
        if let Item::Label {
            text, look, area, ..
        } = item
        {
            Some((text.as_str(), *look, *area))
        } else {
            None
        }
    })
}

fn place_of(world: &World, wanted: &str) -> (TextLook, Area) {
    let (_, look, area) = labels_of(last_picture(world))
        .find(|(text, ..)| *text == wanted)
        .unwrap_or_else(|| panic!("{wanted}: {:?}", answer(world)));
    (look, area)
}

fn numbers_in(lines: &[&str]) -> Vec<u32> {
    let text = lines.join(" ").replace(['(', ')'], "");
    text.split(' ').map(|word| word.parse().unwrap()).collect()
}

#[test]
fn a_value_of_several_lines_breaks_no_number_and_is_whole_in_the_narrowest_window() {
    for width in [800.0, 480.0] {
        let mut world = opened_over(tabs(1));
        world.change_the_window(|window| {
            window.size = Size {
                width,
                height: 600.0,
            };
        });

        runs(&mut world, "(iota 40)");

        let lines = answer(&world);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(numbers_in(&lines), (0..40).collect::<Vec<_>>());
        for line in lines {
            let (look, area) = place_of(&world, line);
            assert!(look.is_in_the_font_of_the_terminal);
            assert!(area.width >= WIDTH_OF_56_COLUMNS, "{width}: {area:?}");
        }
    }
}

#[test]
fn the_wheel_scrolls_a_long_value_to_its_cut_end() {
    let mut world = opened_over(tabs(1));

    runs(&mut world, "(iota 5000)");

    let first = answer(&world)[0].to_owned();
    assert!(first.starts_with("(0 1 2 3"), "{first}");
    let on_the_answer = middle_of(place_of(&world, &first).1);
    for _ in 0..20 {
        world.turn_the_wheel(-20.0, (on_the_answer, &[]));
    }
    assert!(!answer(&world).contains(&&*first));
    let last = answer(&world)
        .last()
        .map(|line| (*line).to_owned())
        .unwrap();
    assert!(last.ends_with('…'), "{last}");

    runs(&mut world, "(iota 4999)");
    assert_eq!(answer(&world)[0], first);
}

#[test]
fn a_changed_text_takes_the_value_away() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, "(+ 1 2)");
    assert_eq!(answer(&world), ["3"]);

    world.type_text(" ");

    assert_eq!(text_of_the_field(&world), "(+ 1 2) ");
    assert_eq!(answer(&world), [""; 0]);
}

#[test]
fn an_error_stands_while_the_text_is_corrected_and_the_value_takes_its_place() {
    let mut world = opened_over(tabs(2));
    runs(&mut world, "(slect-tab 2)");
    let error = [SENTENCE_OF_A_MISSPELLED_NAME, NEAREST_NAME];

    write(&mut world, " ");
    assert_eq!(text_of_the_field(&world), "(slect-tab 2) ");
    assert_eq!(answer(&world), error);

    runs(&mut world, "(select-tab 2)");
    assert_eq!(answer(&world), ["#t"]);
}

#[test]
fn an_error_is_gone_when_the_text_is_no_expression_any_more() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, "(slect-tab 2)");
    world.press_and_let_go(command("a"));
    world.press_and_let_go(named(BACKSPACE));
    let commands = every_command(&mut world);
    assert_eq!(commands.len(), COUNT_OF_THE_DEFAULT_COMMANDS);

    write(&mut world, "(slect-tab 2)");
    assert_eq!(answer(&world), [""; 0]);
}

#[test]
fn an_error_that_is_gone_while_its_expression_runs_again_does_not_come_back() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, "(begin (open-tab) (length 3))");
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_ne!(answer(&world), [""; 0]);

    world.press_and_let_go(named(ENTER));
    world.wait_as_the_app_does(200);
    assert_eq!(answer(&world), [""; 0]);
    world.type_text(" ");
    assert_eq!(answer(&world), [""; 0]);
}

#[test]
fn a_palette_that_opens_again_holds_neither_a_value_nor_an_error() {
    for text in ["(+ 1 2)", "(length 3)"] {
        let mut world = opened_over(tabs(1));
        runs(&mut world, text);

        world.press_and_let_go(named(ESCAPE));
        press_the_key_of_the_palette(&mut world);

        assert_eq!(text_of_the_field(&world), "");
        let commands = every_command(&mut world);
        assert_eq!(commands.len(), COUNT_OF_THE_DEFAULT_COMMANDS);
        write(&mut world, text);
        assert_eq!(answer(&world), [""; 0]);
    }
}

#[test]
fn the_answer_before_stands_for_200_milliseconds_while_the_expression_runs_again() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, "(open-tab)");
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(answer(&world), ["2"]);

    world.press_and_let_go(named(ENTER));
    world.wait_as_the_app_does(199);
    assert_eq!(answer(&world), ["2"]);
    world.wait_as_the_app_does(1);
    assert_eq!(answer(&world), [""; 0]);
    world.holder.accept_the_last_with(3);
    world.settle();

    assert_eq!(answer(&world), ["3"]);
}

#[test]
fn an_answer_that_comes_at_once_stands_in_each_picture() {
    let mut world = opened_over(tabs(1));
    runs(&mut world, "(+ 1 2)");
    world.forget();

    world.press_and_let_go(named(ENTER));
    world.type_text("");

    assert_eq!(answer(&world), ["3"]);
    for picture in pictures(&world) {
        assert!(labels_of(picture).any(|(text, ..)| text == "3"));
    }
}

#[test]
fn an_error_stands_under_the_field_and_comes_as_no_notice() {
    let mut world = opened_over(tabs(1));

    runs(&mut world, "(slect-tab 2)");

    let wanted = [SENTENCE_OF_A_MISSPELLED_NAME, NEAREST_NAME];
    assert_eq!(answer(&world), wanted);
    assert_eq!(world.notice(), None);
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn an_error_that_holds_a_long_value_is_cut() {
    let mut world = opened_over(tabs(1));

    runs(&mut world, "(+ 1 (iota 5000))");

    let lines = answer(&world);
    assert!(lines[0].contains("값의 종류가 맞지 않아요"), "{lines:?}");
    assert!(lines[1..].iter().all(|line| line.chars().count() <= 56));
    assert_eq!(world.notice(), None);
}

#[test]
fn voiceover_gets_each_answer_and_200_letters_at_most() {
    let mut world = opened_over(tabs(1));
    world.forget();

    runs(&mut world, "(+ 1 2)");
    runs(&mut world, "(slect-tab 2)");
    runs(&mut world, "(iota 5000)");

    let announced = world.announced();
    let error = format!("{SENTENCE_OF_A_MISSPELLED_NAME} {NEAREST_NAME}");
    assert_eq!(announced[..2], ["3", &error]);
    assert_eq!(announced.len(), 3);
    assert!(announced[2].starts_with("(0 1 2"), "{}", announced[2]);
    assert!(announced[2].ends_with('…'));
    assert_eq!(announced[2].chars().count(), MOST_LETTERS_SAID + 1);
}
