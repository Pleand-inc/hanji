#![cfg(test)]

use hanji_configuration::pipe::picture::{Clusters, Field, Item, TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_window::windows::faces::Lettering;

use super::sheet::{BASE, RED, Sheet, faces};

const GEAR: &str = "\u{2699}";
const GEAR_AS_AN_EMOJI: &str = "\u{2699}\u{FE0F}";
const STAR: &str = "\u{2B50}";
const STAR_AS_A_TEXT: &str = "\u{2B50}\u{FE0E}";
const TRIANGLE: &str = "\u{25B6}";
const LETTERS: &str = "a1#";
const LETTERS_AS_A_TEXT: &str = "a\u{FE0E}1\u{FE0E}#\u{FE0E}";
const SIGNS_OF_AN_AGENT: [&str; 5] = ["\u{23FA}", "\u{2733}", "\u{2714}", "\u{2139}", "\u{26A0}"];
const SIGNS_WITHOUT_AN_EMOJI: [&str; 2] = ["\u{2717}", "\u{273B}"];
const HEART: &str = "\u{2764}\u{FE0F}";
const HEART_ON_FIRE: &str = "\u{2764}\u{FE0F}\u{200D}\u{1F525}";
const EMOJI: [&str; 7] = [
    "\u{1F600}",
    STAR,
    GEAR_AS_AN_EMOJI,
    "\u{25B6}\u{FE0F}",
    "\u{261D}\u{1F3FD}",
    HEART_ON_FIRE,
    "1\u{FE0F}\u{20E3}",
];
const SIZE: f32 = 20.0;
const PLACE: Point = Point { x: 40.0, y: 60.0 };
const AREA: Area = Area {
    x: 40.0,
    y: 60.0,
    width: 200.0,
    height: 40.0,
};

fn look(is_in_the_font_of_the_terminal: bool) -> TextLook {
    TextLook {
        is_in_the_font_of_the_terminal,
        is_bold: false,
        size: SIZE,
    }
}

fn label(text: &str) -> Item {
    Item::Label {
        area: AREA,
        look: look(false),
        align: TextAlign::Start,
        color: RED,
        text: text.to_owned(),
    }
}

fn cell(text: &str) -> Item {
    let mut clusters = Clusters::default();
    clusters.push((0, 2), text);
    Item::Cells {
        point: PLACE,
        is_bold: false,
        is_italic: false,
        color: RED,
        clusters,
    }
}

fn field(text: &str) -> Item {
    Item::Field(Field {
        area: AREA,
        look: look(false),
        color: RED,
        color_of_the_cursor: RED,
        color_of_the_selection: BASE,
        has_the_cursor_before_the_selection: false,
        before: text.to_owned(),
        selected: String::new(),
        composition: String::new(),
        after: String::new(),
    })
}

const fn lies_between(part: u8, [one, other]: [u8; 2]) -> bool {
    if one < other {
        one <= part && part <= other
    } else {
        other <= part && part <= one
    }
}

const fn is_from_the_ground_to_the_text(color: Color) -> bool {
    lies_between(color.red, [BASE.red, RED.red])
        && lies_between(color.green, [BASE.green, RED.green])
        && lies_between(color.blue, [BASE.blue, RED.blue])
}

fn has_the_one_color_of_its_text(item: Item) -> bool {
    let sheet = Sheet::with(vec![item]);
    let ink = sheet.ink();
    assert_ne!(ink, []);
    ink.into_iter()
        .all(|(column, row)| is_from_the_ground_to_the_text(sheet.color_at(column, row)))
}

fn families_that_draw((text, lettering): (&str, Lettering), families: &[&str]) -> Vec<String> {
    let faces = faces(families, SIZE);
    let format = match lettering {
        Lettering::OfTheTerminal => faces.format_of_the_cells(false, false),
        Lettering::OfTheInterface => faces.format_of_a_label(look(false)),
    };
    let layout = faces.laid((text, lettering), (&format, AREA.width, AREA.height));
    let runs = layout.glyph_runs().into_iter();
    let mut families: Vec<String> = runs.map(|run| run.font_face.family_name()).collect();
    families.dedup();
    families
}

#[test]
fn a_sign_of_an_agent_has_the_color_of_its_text_in_a_label_a_field_and_a_cell() {
    let signs = SIGNS_OF_AN_AGENT.into_iter().chain(SIGNS_WITHOUT_AN_EMOJI);
    for sign in signs.chain([GEAR, STAR_AS_A_TEXT]) {
        for item in [label(sign), field(sign), cell(sign)] {
            assert!(has_the_one_color_of_its_text(item), "{sign}");
        }
    }
}

#[test]
fn an_emoji_has_its_own_colors_in_a_label_a_field_and_a_cell() {
    for emoji in EMOJI {
        for (place, item) in [
            ("a label", label(emoji)),
            ("a field", field(emoji)),
            ("a cell", cell(emoji)),
        ] {
            assert!(!has_the_one_color_of_its_text(item), "{emoji} in {place}");
        }
    }
}

fn width_of(text: &str) -> u16 {
    let ink = Sheet::with(vec![label(text)]).ink();
    let first = ink.iter().map(|(column, _)| *column).min().unwrap();
    let last = ink.iter().map(|(column, _)| *column).max().unwrap();
    last - first
}

#[test]
fn an_emoji_of_several_characters_is_as_wide_as_one() {
    assert!(width_of(HEART_ON_FIRE) < width_of(&format!("{HEART}\u{1F525}")) * 3 / 4);
}

#[test]
fn a_sign_is_drawn_by_the_first_described_family_that_has_it_or_by_that_of_the_signs() {
    for (sign, families, drawn_by) in [
        (TRIANGLE, &["Cascadia Mono"][..], "Cascadia Mono"),
        (TRIANGLE, &["Consolas", "Cascadia Mono"], "Cascadia Mono"),
        (
            TRIANGLE,
            &["Cascadia Mono", "Segoe UI Symbol"],
            "Cascadia Mono",
        ),
        (
            TRIANGLE,
            &["Segoe UI Symbol", "Cascadia Mono"],
            "Segoe UI Symbol",
        ),
        (GEAR, &["Consolas", "Cascadia Mono"], "Segoe UI Symbol"),
    ] {
        let found = families_that_draw((sign, Lettering::OfTheTerminal), families);
        assert_eq!(found, [drawn_by], "{sign} {families:?}");
    }
}

#[test]
fn letters_digits_and_signs_of_ascii_stay_in_the_family_of_the_label() {
    for text in [LETTERS, LETTERS_AS_A_TEXT] {
        let found = families_that_draw((text, Lettering::OfTheInterface), &[]);
        assert_eq!(found, ["Segoe UI"], "{text}");
    }
}

#[test]
fn a_sign_beside_an_emoji_and_letters_keeps_the_color_of_the_text() {
    let alone = has_the_one_color_of_its_text(label(&format!("\u{C124}\u{C815} {GEAR}")));
    let with_an_emoji = has_the_one_color_of_its_text(label(&format!("{GEAR} {STAR}")));
    assert_eq!([alone, with_an_emoji], [true, false]);
}
