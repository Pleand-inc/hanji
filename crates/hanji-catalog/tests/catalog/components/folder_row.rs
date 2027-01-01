#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;
use hanji_lisp::Data;

use crate::components::document::{Document, LONG_FOLDER, WIDTH_OF_THE_LONG_FOLDER};
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, shipped_with_the_node,
};

const PLACE: (u16, u16) = (440, 56);
const OTHER_FOLDERS: &str = "(row-of-other-folders look)";

struct Row {
    whole: Drawn,
    texts: Vec<Drawn>,
}

impl Row {
    fn built(node: &str, appearance: Appearance) -> Self {
        let drawn = drawn(node, PLACE, appearance);
        let texts = drawn.iter();
        let texts = texts.filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)));
        Self {
            whole: drawn[0].clone(),
            texts: texts.cloned().collect(),
        }
    }

    fn told(&self) -> Vec<String> {
        self.texts.iter().map(|text| text.text().text).collect()
    }

    fn backgrounds(&self) -> [Option<Color>; 2] {
        let style = &self.whole.node.style;
        [style.background, style.hover_background]
    }

    fn room_over_and_under(&self, texts: std::ops::Range<usize>) -> [f32; 2] {
        let first = self.texts[texts.start].area;
        let last = self.texts[texts.end - 1].area;
        [first.y, self.whole.area.height - last.y - last.height]
    }
}

fn row_of(folder: &str, is_chosen: &str) -> String {
    format!("(row-of-folder \"{folder}\" {is_chosen} look)")
}

fn choosing(folder: &str) -> Order {
    Order {
        command: "choose-start-folder".to_owned(),
        arguments: vec![Data::Text(folder.to_owned())],
    }
}

#[test]
fn the_chosen_folder_is_told_by_a_sign_a_line_a_surface_and_a_bold_name() {
    let chosen = Row::built(&row_of("~/work/shop", "#t"), Appearance::Dark);
    let another = Row::built(&row_of("~/work/shop", "#f"), Appearance::Dark);

    for row in [&chosen, &another] {
        assert_eq!(row.whole.area, area((0.0, 0.0), (440.0, 56.0)));
        assert_eq!(row.whole.node.on_click, Some(choosing("~/work/shop")));
    }
    for (one, other) in chosen.texts.iter().zip(&another.texts) {
        assert_eq!(one.area, other.area);
    }
    assert_eq!(chosen.told(), ["shop", "~/work/shop", "✓"]);
    assert_eq!(another.told(), ["shop", "~/work/shop", ""]);
    assert_eq!(chosen.backgrounds(), [Some(color(0x2a_2a2e)); 2]);
    assert_eq!(
        another.backgrounds(),
        [Some(color(0x23_2326)), Some(color(0x34_343a))]
    );
    let lines = [&chosen, &another].map(|row| row.whole.node.style.borders.around);
    assert_eq!(lines, [Some(color(0x5b_8def)), None]);
    let are_bold = [&chosen, &another].map(|row| row.texts[0].text().is_bold);
    assert_eq!(are_bold, [true, false]);
    let labels = [&chosen, &another].map(|row| row.whole.node.label.as_deref());
    assert_eq!(
        labels,
        [Some("shop, ~/work/shop, 고름"), Some("shop, ~/work/shop")]
    );
}

#[test]
fn the_texts_of_the_row_stand_in_the_middle_of_its_height_16_points_from_its_edges() {
    let row = Row::built(&row_of("~/work/shop", "#t"), Appearance::Dark);
    let [name, path, sign] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };

    assert_near(row.whole.node.style.radius, 10.0);
    assert_near(name.area.x, 16.0);
    assert_near(path.area.x, 16.0);
    assert_near(path.area.y, name.area.y + name.area.height + 2.0);
    assert_eq!((sign.area.x, sign.area.width), (410.0, 14.0));
    for (text, size, written) in [(name, 14.0, 0xe6_e6e8), (path, 12.0, 0xad_adb5)] {
        assert_near(text.text().size, size);
        assert_eq!(text.text().color, Some(color(written)));
    }
    for texts in [0..2, 2..3] {
        let [over, under] = row.room_over_and_under(texts);
        assert_near(over, under);
    }
}

#[test]
fn a_folder_that_is_not_chosen_stands_on_the_panel_in_the_light_appearance() {
    let row = Row::built(&row_of("~/work/shop", "#f"), Appearance::Light);

    assert_near(row.whole.node.style.radius, 10.0);
    assert_eq!(
        row.backgrounds(),
        [Some(color(0xf3_f3f5)), Some(color(0xde_dee4))]
    );
    for (text, size, written) in [
        (&row.texts[0], 14.0, 0x1d_1d1f),
        (&row.texts[1], 12.0, 0x55_555c),
    ] {
        assert_near(text.text().size, size);
        assert_eq!(text.text().color, Some(color(written)));
    }
}

#[test]
fn the_home_folder_has_a_name_of_its_own() {
    let row = Row::built(&row_of("~/", "#f"), Appearance::Light);

    assert_eq!(row.told()[..2], ["홈 폴더", "~/"]);
}

#[test]
fn a_path_that_does_not_fit_ends_before_the_sign_and_moves_nothing() {
    let node = row_of(LONG_FOLDER, "#t");

    let long = Row::built(&node, Appearance::Light);
    let short = Row::built(&row_of("~/shop", "#t"), Appearance::Light);

    let line = long.texts[1].area;
    assert_near(line.x + line.width, 410.0 - 16.0);
    assert_eq!(long.texts[2].area, short.texts[2].area);
    let document =
        Document::drawn_with(&shipped_with_the_node(&node, PLACE), &[NAME_OF_THE_EXAMPLE]);
    assert!(document.cuts_with_an_ellipsis((LONG_FOLDER, WIDTH_OF_THE_LONG_FOLDER)));
}

#[test]
fn the_row_under_the_folders_holds_its_words_alone_where_the_names_start() {
    let row = Row::built(OTHER_FOLDERS, Appearance::Light);

    assert_eq!(row.whole.area, area((0.0, 0.0), (440.0, 56.0)));
    let style = &row.whole.node.style;
    assert_near(style.radius, 10.0);
    assert_eq!(style.borders.around, None);
    assert_eq!(
        row.backgrounds(),
        [Some(color(0xf3_f3f5)), Some(color(0xde_dee4))]
    );
    assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
    let told: Vec<String> = row
        .told()
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect();
    assert_eq!(told, ["다른 폴더 고르기…"]);
    let words = &row.texts[0];
    assert_near(words.area.x, 16.0);
    assert_near(words.text().size, 14.0);
    assert_eq!(words.text().color, Some(color(0x1d_1d1f)));
    assert!(!words.text().is_bold);
    let [over, under] = row.room_over_and_under(0..1);
    assert_near(over, under);
    let label = row.whole.node.label.as_deref();
    assert_eq!(label, Some("다른 폴더 고르기…"));
    let clicked = Order {
        command: "choose-other-start-folder".to_owned(),
        arguments: Vec::new(),
    };
    assert_eq!(row.whole.node.on_click, Some(clicked));
}

#[test]
fn the_row_under_the_folders_has_the_dark_look_of_another_folder() {
    let row = Row::built(OTHER_FOLDERS, Appearance::Dark);

    assert_eq!(
        row.backgrounds(),
        [Some(color(0x23_2326)), Some(color(0x34_343a))]
    );
    assert_eq!(row.texts[0].text().color, Some(color(0xe6_e6e8)));
}
