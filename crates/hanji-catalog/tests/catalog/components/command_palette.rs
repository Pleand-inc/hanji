#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;

use crate::components::drawn::{Drawn, area, assert_near, children_of, color, drawn};

const PLACE: (u16, u16) = (560, 344);
const NAME_OF_THE_FIELD: &str = "명령 이름이나 (식)";
const NOTHING_IS_FOUND: &str = "맞는 명령이 없어요";
const START_OF_THE_TEXTS: f32 = 12.0;

struct Palette {
    whole: Drawn,
    head: Drawn,
    field: Drawn,
    list: Drawn,
    rows: Vec<Vec<Drawn>>,
}

impl Palette {
    fn as_high_as_its_commands((text, count): (&str, usize)) -> Self {
        Self::held_by("column", (text, count))
    }

    fn as_high_as_its_place(count: usize) -> Self {
        Self::held_by("row", ("", count))
    }

    fn held_by(holder: &str, (text, count): (&str, usize)) -> Self {
        let command = "(table :name 'new-tab :title \"새 탭\" :chosen #f)";
        let node = format!(
            "({holder} (command-palette-of (view-of '() #f appearance)
               (palette-with-commands \"{text}\" (list {}))))",
            command.repeat(count)
        );
        let drawn = drawn(&node, PLACE, Appearance::Light);
        let [head, list] = children_of(&drawn[1..])[..] else {
            panic!("{drawn:?}");
        };
        Self {
            whole: drawn[1].clone(),
            head: head[0].clone(),
            field: head[2].clone(),
            list: list[0].clone(),
            rows: children_of(list).into_iter().map(<[_]>::to_vec).collect(),
        }
    }

    fn rows_seen_whole(&self) -> usize {
        let end = self.list.area.y + self.list.area.height;
        let rows = self.rows.iter().map(|row| row[0].area);
        rows.filter(|row| row.y + row.height <= end).count()
    }
}

fn with_an_answer((holder, typed): (&str, &str), answer: &str) -> Vec<Drawn> {
    let node = format!(
        "({holder} (command-palette-of (view-of '() #f appearance)
           (palette-with-answer \"{typed}\" {answer})))"
    );
    drawn(&node, PLACE, Appearance::Light)[1..].to_vec()
}

fn texts_under_the_field(palette: &[Drawn]) -> Vec<Drawn> {
    let under = children_of(palette)[1].iter();
    under
        .filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)))
        .cloned()
        .collect()
}

#[test]
fn a_palette_with_every_command_holds_the_field_over_a_list_that_scrolls() {
    let palette = Palette::as_high_as_its_place(10);

    let style = &palette.whole.node.style;
    assert_eq!(palette.whole.area, area((0.0, 0.0), (560.0, 344.0)));
    assert_eq!(style.background, Some(color(0xf6_f6f8)));
    assert_near(style.radius, 10.0);
    assert_eq!(style.borders.around, Some(color(0xcf_cfd6)));
    assert_eq!(palette.head.area, area((0.0, 0.0), (560.0, 48.0)));
    let under_the_head = palette.head.node.style.borders.bottom;
    assert_eq!(under_the_head, Some(color(0xcf_cfd6)));
    let NodeKind::Scroll = palette.list.node.kind else {
        panic!("{:?}", palette.list.node);
    };
    assert_eq!(palette.rows.len(), 10);
    assert_eq!(palette.rows_seen_whole(), 8);
    for (place, row) in palette.rows.iter().enumerate() {
        let before = f32::from(u8::try_from(place).unwrap()) * 36.0;
        assert_eq!(row[0].area, area((4.0, 52.0 + before), (552.0, 36.0)));
        assert_near(row[1].area.x, START_OF_THE_TEXTS);
    }
}

#[test]
fn the_field_stands_in_the_middle_of_its_row_and_an_empty_one_shows_its_name() {
    for (typed, shown, written) in [
        ("", NAME_OF_THE_FIELD, 0x55_555c),
        ("서랍", "서랍", 0x1d_1d1f),
    ] {
        let field = Palette::as_high_as_its_commands((typed, 3)).field;

        assert!(field.node.is_the_find_field());
        assert_eq!(field.node.label.as_deref(), Some(NAME_OF_THE_FIELD));
        let text = field.text();
        assert_eq!(text.text, shown);
        assert_near(text.size, 14.0);
        assert_eq!(text.color, Some(color(written)));
        assert_near(field.area.x, START_OF_THE_TEXTS);
        assert_near(field.middle_of_the_height(), 24.0);
    }
}

#[test]
fn a_palette_is_as_high_as_its_commands_and_says_when_there_is_none() {
    let with_three = Palette::as_high_as_its_commands(("서랍", 3));
    let without_one = Palette::as_high_as_its_commands(("zzz", 0));

    assert_near(with_three.whole.area.height, 164.0);
    assert_near(without_one.whole.area.height, 92.0);
    let [row, words] = &without_one.rows[0][..] else {
        panic!("{:?}", without_one.rows);
    };
    assert_near(row.area.height, 36.0);
    assert_eq!(row.node.on_click, None);
    assert_eq!(words.node.on_click, None);
    let text = words.text();
    assert_eq!(text.text, NOTHING_IS_FOUND);
    assert_near(text.size, 13.0);
    assert_eq!(text.color, Some(color(0x55_555c)));
    assert_eq!(
        words.area.x.total_cmp(&with_three.rows[0][1].area.x),
        std::cmp::Ordering::Equal
    );
}

#[test]
fn an_expression_stands_alone_in_the_font_of_the_terminals_without_a_line_under_it() {
    let typed = "(length (get (view) :tabs))";

    let palette = with_an_answer(("column", typed), "#f");

    assert_near(palette[0].area.height, 48.0);
    let parts = children_of(&palette);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0][0].node.style.borders.bottom, None);
    let field = &parts[0][1];
    assert!(field.node.is_the_find_field());
    let text = field.text();
    assert_eq!(text.text, typed);
    assert!(text.is_in_the_font_of_the_terminal);
    assert_near(text.size, 14.0);
    assert_eq!(text.color, Some(color(0x1d_1d1f)));
}

#[test]
fn a_value_stands_under_the_expression_in_lines_of_the_font_of_the_terminals() {
    let answer = "(table :sentence #f :lines (list \"(0 1\" \"2)\"))";

    let palette = with_an_answer(("column", "(iota 3)"), answer);

    let head = &children_of(&palette)[0][0];
    assert_eq!(head.node.style.borders.bottom, Some(color(0xcf_cfd6)));
    let lines = texts_under_the_field(&palette);
    assert_eq!(lines.len(), 2);
    for (line, written) in lines.iter().zip(["(0 1", "2)"]) {
        let text = line.text();
        assert_eq!(text.text, written);
        assert!(text.is_in_the_font_of_the_terminal);
        assert_near(text.size, 12.0);
        assert_eq!(text.color, Some(color(0x1d_1d1f)));
        assert_near(line.area.x, START_OF_THE_TEXTS);
    }
    assert!(palette.iter().all(|drawn| drawn.node.on_click.is_none()));
}

#[test]
fn an_error_stands_in_its_colour_over_what_the_lisp_says_of_it() {
    let sentence = "1번째 글자: 값의 종류가 맞지 않아요";
    let answer =
        format!("(table :sentence \"{sentence}\" :lines (list \"one\" \"two\" \"three\"))");

    let palette = with_an_answer(("column", "(length 3)"), &answer);

    let texts = texts_under_the_field(&palette);
    assert_eq!(texts.len(), 4);
    let told = texts[0].text();
    assert_eq!(told.text, sentence);
    assert!(!told.is_in_the_font_of_the_terminal);
    assert_near(told.size, 13.0);
    assert_eq!(told.color, Some(color(0xa8_221b)));
    let end_of_the_sentence = texts[0].area.y + texts[0].area.height;
    assert_near(texts[1].area.y - end_of_the_sentence, 4.0);
    for line in &texts[1..] {
        let text = line.text();
        assert!(text.is_in_the_font_of_the_terminal);
        assert_near(text.size, 12.0);
        assert_eq!(text.color, Some(color(0x55_555c)));
    }
    assert!(palette.iter().all(|drawn| drawn.node.on_click.is_none()));
}

#[test]
fn a_sentence_without_lines_stands_alone_under_the_expression() {
    let sentence = "1번째 글자: 파일에서만 쓸 수 있어요. init.scm에 적어 주세요";
    let answer = format!("(table :sentence \"{sentence}\" :lines (list))");

    let palette = with_an_answer(("column", "(load 1)"), &answer);

    let texts = texts_under_the_field(&palette);
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text().text, sentence);
}

#[test]
fn more_lines_than_fit_scroll_under_the_field() {
    let answer = "(table :sentence #f :lines (map (lambda (n) \"1 2 3\") (iota 130)))";

    let palette = with_an_answer(("row", "(iota 5000)"), answer);

    assert_near(palette[0].area.height, 344.0);
    let parts = children_of(&palette);
    assert_eq!(parts[0][0].area, area((0.0, 0.0), (560.0, 48.0)));
    assert!(matches!(parts[1][0].node.kind, NodeKind::Scroll));
    let lines = texts_under_the_field(&palette);
    assert_eq!(lines.len(), 130);
    let end_of_the_place = parts[1][0].area.y + parts[1][0].area.height;
    assert!(lines[129].area.y > end_of_the_place);
}
