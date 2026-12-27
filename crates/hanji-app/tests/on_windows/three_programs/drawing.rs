#![cfg(test)]

use std::env;
use std::fs;
use std::thread;
use std::time::Duration;

use hanji_protocol::look::{Attribute, Attributes, Color, Look, Underline};

use super::person::Person;
use super::picture::{KeptAtTheEnd, Picture, Rgb};

const FILE_OF_THE_KEPT_PICTURE: &str = "HANJI_PICTURE_OF_THE_TEST";
const HEIGHT_OVER_THE_ROW_OF_THE_TAB: usize = 4;
const HEIGHT_OVER_THE_NAME_OF_THE_TAB: usize = 11;
const HEIGHT_BELOW_EVERY_TEXT: usize = 400;
const PLACE_IN_THE_LIST: usize = 100;
const FEWEST_PIXELS_OF_A_WORD: usize = 20;
const TIME_TO_DRAW_THE_LAST_LINE: Duration = Duration::from_secs(1);

const WORDS_IN_THEIR_LOOKS: &str = "\x1b[38;2;255;0;0;48;2;0;0;255mHEFT\x1b[0m plain \
    \x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munderlined\x1b[0m \x1b[9mstruck\x1b[0m\r\n";
const LETTERS_OF_OTHER_FONTS: &str = "ls 한글 😀\r\n";
const RED: Color = Color::Direct {
    red: 255,
    green: 0,
    blue: 0,
};
const BLUE: Color = Color::Direct {
    red: 0,
    green: 0,
    blue: 255,
};

struct ColorsOfTheWindow {
    list: Rgb,
    shown_tab: Rgb,
    line: Rgb,
    terminal: Rgb,
}

const LIGHT: ColorsOfTheWindow = ColorsOfTheWindow {
    list: Rgb(0xF3, 0xF3, 0xF5),
    shown_tab: Rgb(0xDC, 0xDC, 0xE2),
    line: Rgb(0xCF, 0xCF, 0xD6),
    terminal: Rgb(0xFF, 0xFF, 0xFF),
};
const DARK: ColorsOfTheWindow = ColorsOfTheWindow {
    list: Rgb(0x23, 0x23, 0x26),
    shown_tab: Rgb(0x3F, 0x3F, 0x46),
    line: Rgb(0x3F, 0x3F, 0x46),
    terminal: Rgb(0x1C, 0x1C, 0x1E),
};

fn shows_the_list_with_a_tab_and_a_line_beside_it(picture: &Picture) -> bool {
    [LIGHT, DARK].iter().any(|colors| {
        let from_left_to_right = [colors.list, colors.line, colors.terminal];
        picture.at(PLACE_IN_THE_LIST, HEIGHT_OVER_THE_ROW_OF_THE_TAB) == colors.list
            && picture.at(PLACE_IN_THE_LIST, HEIGHT_OVER_THE_NAME_OF_THE_TAB) == colors.shown_tab
            && picture.colors_from_left_to_right_at(HEIGHT_BELOW_EVERY_TEXT) == from_left_to_right
    })
}

fn shows_red_letters_on_a_blue_ground(picture: &Picture) -> bool {
    let of_the_ground = picture.count(|color| color == Rgb(0, 0, 255));
    let of_the_letters =
        picture.count(|Rgb(red, green, blue)| red > 150 && green < 60 && blue < 105);
    of_the_ground > FEWEST_PIXELS_OF_A_WORD && of_the_letters > FEWEST_PIXELS_OF_A_WORD
}

fn types_out_the_words(person: &Person, words: &str) {
    let file = person.stage.room.at("words.txt");
    fs::write(&file, words).unwrap();
    person.types_the_line(&format!("type {}", file.display()));
}

fn look_with(attribute: Attribute) -> Look {
    Look {
        attributes: Attributes::default().with(attribute),
        ..Look::default()
    }
}

#[test]
fn a_shell_is_shown_with_its_prompt_and_its_cursor_beside_the_list_with_its_tab() {
    let mut person = Person::at_the_keyboard("shell-in-the-window");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let cursor = tab.cursor();
    let prompt = &tab.lines()[usize::from(cursor.row)];
    assert!(prompt.ends_with('>'), "{prompt}");
    assert_eq!(usize::from(cursor.column), prompt.chars().count());
    assert!(cursor.is_shown);
    person.until_the_window_shows(
        "the list with one tab, the line beside it and the terminal",
        shows_the_list_with_a_tab_and_a_line_beside_it,
    );
}

#[test]
fn words_of_the_program_are_shown_in_their_colors_and_faces() {
    let mut person = Person::at_the_keyboard("colors-and-faces");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    types_out_the_words(&person, WORDS_IN_THEIR_LOOKS);
    tab.until_it_has_the_line("HEFT plain bold italic underlined struck");

    let red_on_blue = Look {
        text: RED,
        background: BLUE,
        ..Look::default()
    };
    let underlined = Look {
        underline: Underline::Straight,
        ..Look::default()
    };
    assert_eq!(tab.look_of("HEFT"), red_on_blue);
    assert_eq!(tab.look_of("plain"), Look::default());
    assert_eq!(tab.look_of("bold"), look_with(Attribute::Bold));
    assert_eq!(tab.look_of("italic"), look_with(Attribute::Italic));
    assert_eq!(tab.look_of("underlined"), underlined);
    assert_eq!(tab.look_of("struck"), look_with(Attribute::StruckOut));
    person.until_the_window_shows("red on blue", shows_red_letters_on_a_blue_ground);
}

#[test]
#[ignore = "a step of the workflow names the file and starts it"]
fn a_typed_command_and_its_output_are_in_a_kept_picture_of_the_screen() {
    let file = env::var_os(FILE_OF_THE_KEPT_PICTURE).unwrap().into();
    let mut person = Person::at_the_keyboard("kept-picture");
    let kept = KeptAtTheEnd { file };
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.types_the_line("chcp 65001");
    types_out_the_words(
        &person,
        &format!("{LETTERS_OF_OTHER_FONTS}{WORDS_IN_THEIR_LOOKS}"),
    );
    person.types_the_line("echo typed-in-the-window");

    tab.until_it_has_the_line("typed-in-the-window");
    person.until_the_window_shows("red on blue", shows_red_letters_on_a_blue_ground);
    thread::sleep(TIME_TO_DRAW_THE_LAST_LINE);
    drop(kept);
}
