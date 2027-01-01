#![cfg(test)]

use hanji_app::block::{Block, BlockButton, KeyOfAButton};
use hanji_app::own_look::{
    BLANK_BETWEEN_THE_BUTTONS, HEIGHT_OF_A_BUTTON, LEAST_HEIGHT_OF_A_ROW, LEAST_WIDTH_OF_A_BUTTON,
    OwnLook, POINTS_OF_A_SMALL_TEXT, POINTS_OF_A_TEXT, RADIUS_OF_A_BUTTON, RADIUS_OF_A_SURFACE,
    Touch,
};
use hanji_app::without_a_holder::{Places, Reason, WithoutAHolder};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::shipped::{ClaudeCommands, Shipped};
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_configuration::tokens::Tokens;

use crate::world::{colors, window};

const LINE: f32 = 1.25;
const WHITE: Rgb = Rgb::new(255, 255, 255);
const PASTE: &str = "붙여넣기";
const CANCEL: &str = "취소";
const NEW_TAB: &str = "새 탭";
const TRY_AGAIN: &str = "다시 시도";

const fn grey(level: u8) -> Rgb {
    Rgb::new(level, level, level)
}

fn on_white(text: u8) -> Colors {
    Colors {
        text: grey(text),
        background: WHITE,
        ..colors()
    }
}

fn whole() -> Area {
    Area::at_the_origin(window().size)
}

fn button(title: &'static str, is_the_first_choice: bool) -> BlockButton {
    BlockButton {
        number: 1,
        title,
        key: None,
        is_the_first_choice,
    }
}

fn block(text: &str, buttons: Vec<BlockButton>) -> Block {
    Block {
        number_of_the_text: 0,
        text: text.to_owned(),
        covers_what_is_below: true,
        buttons,
    }
}

fn question() -> Block {
    block(
        "3줄을 붙여넣을까요?",
        vec![button(PASTE, true), button(CANCEL, false)],
    )
}

fn shapes_of(block: Block, colors: &Colors) -> Vec<Shape> {
    block.within(whole(), LINE).shapes(colors, None)
}

fn question_with_keys() -> Block {
    let [paste, cancel] = [button(PASTE, true), button(CANCEL, false)];
    block(
        "3줄을 붙여넣을까요?",
        vec![
            BlockButton {
                key: Some(KeyOfAButton::CommandWithReturn),
                ..paste
            },
            BlockButton {
                key: Some(KeyOfAButton::Escape),
                ..cancel
            },
        ],
    )
}

fn names_of_the_keys() -> [&'static str; 2] {
    if cfg!(windows) {
        ["Ctrl+Shift+Enter", "Esc"]
    } else {
        ["⌘↩", "esc"]
    }
}

fn without_a_holder(colors: &Colors) -> Vec<Shape> {
    let places = Places::within(whole(), LINE);
    WithoutAHolder::because_of(Reason::HolderNotStarted).shapes(&places, (colors, Touch::AtRest))
}

fn during_a_try(colors: &Colors) -> Vec<Shape> {
    let places = Places::within(whole(), LINE);
    WithoutAHolder::during_the_first_try().shapes(&places, (colors, Touch::AtRest))
}

#[derive(PartialEq, Debug)]
struct Words {
    area: Area,
    points: f32,
    is_centred: bool,
    color: Color,
}

fn words(shapes: &[Shape], wanted: &str) -> Words {
    let mut found = shapes.iter().filter_map(|shape| {
        if let Shape::Text {
            area,
            look,
            align,
            color,
            text,
        } = shape
        {
            (text == wanted).then_some(Words {
                area: *area,
                points: look.size,
                is_centred: *align == TextAlign::Center,
                color: *color,
            })
        } else {
            None
        }
    });
    found.next().unwrap()
}

fn fill_and_edge_at(shapes: &[Shape], wanted: Area) -> [Option<(Color, f32)>; 2] {
    let fill = shapes.iter().find_map(|shape| {
        if let Shape::Fill {
            area,
            radius,
            color,
        } = shape
        {
            (*area == wanted).then_some((*color, *radius))
        } else {
            None
        }
    });
    let edge = shapes.iter().find_map(|shape| {
        if let Shape::Outline {
            area,
            radius,
            color,
            thickness,
        } = shape
        {
            assert_eq!(thickness.to_bits(), 1.0f32.to_bits());
            (*area == wanted).then_some((*color, *radius))
        } else {
            None
        }
    });
    [fill, edge]
}

#[test]
fn each_measure_is_that_of_its_token_in_the_default_configuration() {
    let shipped = Shipped::with_the_default(ClaudeCommands::default());
    let text = Tokens::of(&shipped).unwrap().text();
    let words: Vec<&str> = text
        .split_whitespace()
        .map(|word| word.trim_end_matches(')'))
        .collect();
    for (name, measure) in [
        ("text-name", POINTS_OF_A_TEXT),
        ("text-small", POINTS_OF_A_SMALL_TEXT),
        ("size-control", HEIGHT_OF_A_BUTTON),
        ("size-button", LEAST_WIDTH_OF_A_BUTTON),
        ("size-row", LEAST_HEIGHT_OF_A_ROW),
        ("spacing-in-row", BLANK_BETWEEN_THE_BUTTONS),
        ("radius-control", RADIUS_OF_A_BUTTON),
        ("radius-group", RADIUS_OF_A_SURFACE),
    ] {
        let written = [format!(":{name}"), measure.to_string()];
        assert!(words.windows(2).any(|pair| pair == written), "{name}");
    }
}

#[test]
fn a_first_choice_is_filled_and_another_button_has_an_edge() {
    let colors = colors();
    let shapes = shapes_of(question(), &colors);
    let [text, background] = [colors.text, colors.background].map(Rgb::opaque);
    let edge = OwnLook::of(&colors).edge;
    for (title, color, expected) in [
        (PASTE, background, [Some((text, RADIUS_OF_A_BUTTON)), None]),
        (CANCEL, text, [None, Some((edge, RADIUS_OF_A_BUTTON))]),
    ] {
        let held = words(&shapes, title);
        assert_eq!(held.color, color, "{title}");
        assert_eq!(fill_and_edge_at(&shapes, held.area), expected, "{title}");
    }
}

#[test]
fn the_words_of_a_button_stand_in_its_middle_in_twelve_points() {
    let colors = colors();
    let without_a_tab = block("열린 탭이 없어요", vec![button(NEW_TAB, true)]);
    for (shapes, title) in [
        (shapes_of(question(), &colors), PASTE),
        (shapes_of(question(), &colors), CANCEL),
        (shapes_of(without_a_tab, &colors), NEW_TAB),
        (without_a_holder(&colors), TRY_AGAIN),
    ] {
        let held = words(&shapes, title);
        assert!(held.is_centred, "{title}");
        assert_eq!([held.points, held.area.height], [12.0, 28.0], "{title}");
    }
}

#[test]
fn a_button_shows_its_key_behind_its_title() {
    let shapes = shapes_of(question_with_keys(), &colors());
    let [confirms, cancels] = names_of_the_keys();
    let first = words(&shapes, &format!("{PASTE} {confirms}"));
    let second = words(&shapes, &format!("{CANCEL} {cancels}"));
    assert!(first.is_centred && second.is_centred);
    assert_eq!(first.area.width, if cfg!(windows) { 176.0 } else { 96.0 });
    assert_eq!(second.area.x, first.area.x + first.area.width + 8.0);
}

#[test]
fn the_buttons_of_a_narrow_window_show_their_titles_alone() {
    let least = if cfg!(windows) { 320.0 } else { 240.0 };
    for (width, shows_the_keys) in [(least, true), (least - 1.0, false), (232.0, false)] {
        let window = Area { width, ..whole() };
        let question = question_with_keys().within(window, LINE);
        let shapes = question.shapes(&colors(), None);
        let [_, cancels] = names_of_the_keys();
        let title = if shows_the_keys {
            format!("{CANCEL} {cancels}")
        } else {
            CANCEL.to_owned()
        };
        let cancel = words(&shapes, &title);
        assert!(cancel.area.x + cancel.area.width <= width, "{width}");
    }
}

#[test]
fn the_accessible_name_of_a_button_is_its_title_alone() {
    let elements = question_with_keys().within(whole(), LINE).elements();
    let labels: Vec<&str> = elements.iter().map(|held| held.label.as_str()).collect();
    assert_eq!(labels, ["3줄을 붙여넣을까요?", PASTE, CANCEL]);
}

#[test]
fn the_only_button_is_the_first_choice() {
    let colors = colors();
    let without_a_tab = block("열린 탭이 없어요", vec![button(NEW_TAB, true)]);
    for (shapes, title) in [
        (shapes_of(without_a_tab, &colors), NEW_TAB),
        (without_a_holder(&colors), TRY_AGAIN),
    ] {
        let held = words(&shapes, title);
        assert_eq!(held.color, colors.background.opaque(), "{title}");
        let expected = [Some((colors.text.opaque(), RADIUS_OF_A_BUTTON)), None];
        assert_eq!(fill_and_edge_at(&shapes, held.area), expected, "{title}");
    }
}

#[test]
fn the_button_is_half_as_strong_while_a_try_runs() {
    let colors = colors();
    let [during, after] = [during_a_try(&colors), without_a_holder(&colors)];
    let halfway = colors.text.halfway_to(colors.background).opaque();
    for (shapes, ground) in [(during, halfway), (after, colors.text.opaque())] {
        let held = words(&shapes, TRY_AGAIN);
        let [fill, _] = fill_and_edge_at(&shapes, held.area);
        assert_eq!(fill, Some((ground, RADIUS_OF_A_BUTTON)));
        assert_eq!(held.color, colors.background.opaque());
    }
}

#[test]
fn a_question_and_a_text_in_the_place_of_a_terminal_stand_on_a_surface() {
    let colors = on_white(0);
    let ended = block("프로그램이 끝났어요", Vec::new());
    for (block, text) in [
        (question(), "3줄을 붙여넣을까요?"),
        (ended, "프로그램이 끝났어요"),
    ] {
        let shapes = shapes_of(block, &colors);
        let held = words(&shapes, text);
        assert_eq!(held.points.to_bits(), 13.0f32.to_bits());
        assert_eq!(held.color, grey(0).opaque());
        let Some(Shape::Fill { area, .. }) = shapes.first() else {
            panic!("{shapes:?} does not begin with a surface");
        };
        let expected = [
            Some((WHITE.opaque(), RADIUS_OF_A_SURFACE)),
            Some((grey(0xcc).opaque(), RADIUS_OF_A_SURFACE)),
        ];
        assert_eq!(fill_and_edge_at(&shapes, *area), expected);
    }
}

#[test]
fn a_window_without_a_holder_and_a_question_follow_the_colors_of_the_terminals() {
    let colors = on_white(0);
    let black = grey(0).opaque();
    let first_line = "터미널을 시작하지 못했어요.";
    let without = without_a_holder(&colors);
    assert_eq!(words(&without, first_line).color, black);
    assert_eq!(
        words(&without, first_line).points.to_bits(),
        13.0f32.to_bits()
    );
    let of_the_question = shapes_of(question(), &colors);
    for (shapes, title) in [(&without, TRY_AGAIN), (&of_the_question, PASTE)] {
        let [fill, _] = fill_and_edge_at(shapes, words(shapes, title).area);
        assert_eq!(fill, Some((black, RADIUS_OF_A_BUTTON)));
    }
    let [_, edge] = fill_and_edge_at(&of_the_question, words(&of_the_question, CANCEL).area);
    assert_eq!(edge, Some((grey(0xcc).opaque(), RADIUS_OF_A_BUTTON)));
}

#[test]
fn a_supporting_text_is_mixed_only_where_it_can_be_read_on_both_grounds() {
    for (text, quiet) in [(0x00, 0x40), (0x40, 0x40), (0x76, 0x76)] {
        let look = OwnLook::of(&on_white(text));
        assert_eq!(look.quiet_text, grey(quiet).opaque(), "{text:x}");
    }
}
