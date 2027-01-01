#![cfg(test)]

use hanji_configuration::document::Document;
use hanji_configuration::drawn_node::{DrawnNode, Ground};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::picture::{Field, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Size};

use crate::drawing::{document_of, draw_with, drawn, shipped_by_hanji};
use crate::examples::example_with;
use crate::read_document::{Element, ReadDocument};
use crate::tools::printed;
use crate::world::{Home, window_with};

const ELEMENTS_OF_A_DOCUMENT: [&str; 7] = ["html", "head", "meta", "title", "style", "body", "div"];
const PRESSED_NODE: &str = ".takes-a-click:active:hover\
                            :not(:has(.takes-a-click:active,.takes-a-click:hover))";
const LINE_OF_THE_SYSTEM_FONT: f32 = 603.0 / 512.0;
const LINE_OF_MENLO: f32 = 149.0 / 128.0;
const BLACK: Color = Color {
    red: 0,
    green: 0,
    blue: 0,
    alpha: u8::MAX,
};

fn node((name, node): (&str, &str)) -> ReadDocument {
    document_of((name, &example_with(node)), &["줄"])
}

fn area((x, y): (f32, f32), (width, height): (f32, f32)) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

fn the_only(mut elements: Vec<&Element>) -> &Element {
    let element = elements.pop().unwrap();
    assert_eq!(elements, Vec::<&Element>::new());
    element
}

fn elements_named_in(document: &str) -> Vec<String> {
    let tags = document.split('<').skip(1).filter(|tag| {
        let first = tag.chars().next();
        first.is_some_and(|letter| letter.is_ascii_alphabetic())
    });
    tags.map(|tag| {
        let letters = tag.chars();
        letters
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
    })
    .collect()
}

fn assert_it_has_only_its_elements(document: &str) {
    for element in elements_named_in(document) {
        let is_known = ELEMENTS_OF_A_DOCUMENT.contains(&element.as_str());
        assert!(is_known, "{element}: {document}");
    }
}

#[test]
fn a_row_stands_at_its_place_with_its_background_and_its_corners() {
    let document = node((
        "document-row",
        "(column :padding 8 (row :height 30 :background \"#dcdce2\" :radius 6))",
    ));

    let row = the_only(document.styled("background", "#dcdce2"));
    assert_eq!(row.area, area((8.0, 8.0), (224.0, 30.0)));
    assert_eq!(row.styled("border-radius"), "6px");
}

#[test]
fn a_node_without_a_size_fills_the_rectangle_of_the_example() {
    let document = node(("document-whole", "(row :background \"#dcdce2\")"));

    let row = the_only(document.styled("background", "#dcdce2"));
    assert_eq!(row.seen, area((0.0, 0.0), (240.0, 60.0)));
}

#[test]
fn a_child_that_is_larger_than_its_node_is_cut_at_the_edge_of_the_node() {
    let document = node((
        "document-cut",
        "(column (row :width 100 :height 30 (row :width 300 :background \"#dcdce2\")))",
    ));

    let inner = the_only(document.styled("background", "#dcdce2"));
    assert_eq!(inner.area, area((0.0, 0.0), (300.0, 30.0)));
    assert_eq!(inner.seen, area((0.0, 0.0), (100.0, 30.0)));
}

#[test]
fn a_text_has_its_look_in_the_font_of_macos() {
    let document = node((
        "document-text",
        "(row (text :size 13 :weight :bold :color \"#1d1d1f\" \"결제\") (text \"정산\"))",
    ));

    let [bold, plain] = document.of_the_class("text")[..] else {
        panic!("{:?}", document.texts());
    };
    for (element, wanted) in [
        (bold, ["결제", "13px", "700", "#1d1d1f"]),
        (plain, ["정산", "13px", "400", "#010101"]),
    ] {
        let [size, weight, color] =
            ["font-size", "font-weight", "color"].map(|name| element.styled(name));
        assert_eq!([element.text.as_str(), &size, &weight, &color], wanted);
        assert!(!element.is("terminal"));
        assert_eq!(element.area.height, 13.0 * LINE_OF_THE_SYSTEM_FONT);
        assert_eq!(
            element.styled("line-height"),
            format!("{}px", element.area.height)
        );
    }
    let families = document.ruled(".text", "font-family");
    assert!(families.starts_with("-apple-system,"), "{families}");
}

#[test]
fn a_text_in_the_font_of_the_terminal_names_the_families_of_the_option() {
    let init = format!(
        "(set-options! :font-families '(\"Menlo\" \"Apple SD Gothic Neo\")) {}",
        example_with("(row (text :font :terminal \"결제\"))")
    );

    let document = document_of(("document-terminal", &init), &["줄"]);

    let text = the_only(document.of_the_class("text"));
    assert!(text.is("terminal"));
    assert_eq!(text.area.height, 13.0 * LINE_OF_MENLO);
    let families = document.ruled(".terminal", "font-family");
    assert!(
        families.starts_with("\"Menlo\",\"Apple SD Gothic Neo\","),
        "{families}"
    );
    let selectors = document.selectors();
    let place_of = |selector: &str| selectors.iter().position(|held| *held == selector);
    assert!(place_of(".text") < place_of(".terminal"), "{selectors:?}");
}

#[test]
fn a_text_stands_in_its_place_as_its_alignment_says() {
    let document = node((
        "document-aligned",
        "(column
           (text :text-align :center \"닫기\")
           (text :text-align :end \"닫기\")
           (text :text-align :start \"닫기\")
           (text \"닫기\"))",
    ));

    let aligned: Vec<(f32, String)> = document
        .of_the_class("text")
        .into_iter()
        .map(|text| (text.area.width, text.styled("text-align")))
        .collect();
    let wanted = ["center", "end", "", ""].map(|align| (240.0, align.to_owned()));
    assert_eq!(aligned, wanted);
}

#[test]
fn a_text_that_does_not_fit_is_cut_with_an_ellipsis() {
    let long = "a".repeat(2_000);

    let document = node(("document-long", &format!("(row (text \"{long}\"))")));

    let text = the_only(document.of_the_class("text"));
    assert_eq!(text.text, long);
    assert_eq!((text.area.x, text.area.width), (0.0, 240.0));
    let rule = ["overflow", "text-overflow", "white-space"]
        .map(|property| document.ruled(".text", property));
    assert_eq!(rule, ["hidden", "ellipsis", "pre"]);
}

#[test]
fn a_border_of_one_side_is_a_line_at_that_edge() {
    for (side, line) in [
        ("top", area((0.0, 0.0), (240.0, 1.0))),
        ("bottom", area((0.0, 59.0), (240.0, 1.0))),
        ("left", area((0.0, 0.0), (1.0, 60.0))),
        ("right", area((239.0, 0.0), (1.0, 60.0))),
    ] {
        let row = format!("(row :border-{side} \"#cfcfd6\")");

        let document = node((&format!("document-border-{side}"), &row));

        let drawn = the_only(document.styled("background", "#cfcfd6"));
        assert_eq!(drawn.area, line, "{side}");
    }
}

#[test]
fn a_border_around_a_node_lies_inside_its_rectangle() {
    let document = node((
        "document-border",
        "(column :padding 8 (row :height 30 :border \"#cfcfd6\" :radius 6))",
    ));

    let border = the_only(document.styled("border", "1px solid #cfcfd6"));
    assert_eq!(border.area, area((8.0, 8.0), (224.0, 30.0)));
    assert_eq!(border.styled("border-radius"), "6px");
    assert_eq!(document.ruled("div", "box-sizing"), "border-box");
}

#[test]
fn the_body_has_the_size_of_the_example_and_holds_all_of_it() {
    let document = node((
        "document-size",
        "(column (row :height 500 :width 500 :background \"#dcdce2\"))",
    ));

    let whole = Size {
        width: 240.0,
        height: 60.0,
    };
    assert_eq!(document.size, whole);
    assert_eq!(document.ruled("body", "margin"), "0");
    assert_eq!(document.ruled(".cut", "overflow"), "clip");
    let row = the_only(document.styled("background", "#dcdce2"));
    assert_eq!(row.seen, Area::at_the_origin(whole));
}

#[test]
fn a_node_without_a_background_stands_on_that_of_the_terminals() {
    let init = format!(
        "(set-options! :light-colors (table :background \"#fafafa\")
                       :dark-colors (table :background \"#1c1c1e\")) {}",
        example_with("(text :color \"#e6e6e8\" \"결제\")")
    );
    for (appearance, background) in [("light", "#fafafa"), ("dark", "#1c1c1e")] {
        let arguments = ["--appearance", appearance, "줄"];

        let document = document_of(("document-ground", &init), &arguments);

        assert_eq!(document.ruled("body", "background"), background);
        assert_eq!(document.of_the_class("ground").len(), 0);
        assert_eq!(document.texts(), ["결제"]);
    }
}

#[test]
fn a_node_shows_its_other_background_while_the_pointer_is_over_it() {
    let document = node((
        "document-pointer",
        "(row :background \"#f3f3f5\" :hover-background \"#e8e8ec\" :radius 6 (text \"결제\"))",
    ));

    let at_rest = the_only(document.of_the_class("at-rest"));
    let hovered = the_only(document.of_the_class("under-the-pointer"));
    assert_eq!(at_rest.styled("background"), "#f3f3f5");
    assert_eq!(hovered.styled("background"), "#e8e8ec");
    assert_eq!(hovered.area, at_rest.area);
    assert_eq!(hovered.styled("border-radius"), "6px");
    for (selector, display) in [
        (".pressed,.under-the-pointer,.node:hover>.at-rest", "none"),
        (".node:hover>.under-the-pointer", "block"),
    ] {
        assert_eq!(document.ruled(selector, "display"), display, "{selector}");
    }
    assert!(document.elements[0].is("node"));
}

#[test]
fn a_node_without_a_background_shows_one_only_under_the_pointer() {
    let document = node(("document-hover", "(row :hover-background \"#e8e8ec\")"));

    let ground = the_only(document.of_the_class("ground"));
    assert!(ground.is("under-the-pointer"));
}

#[test]
fn a_row_with_a_command_shows_its_background_of_a_press_alone_while_it_is_pressed() {
    let document = node((
        "document-press",
        "(row :background \"#f3f3f5\" :hover-background \"#dedee4\"
              :pressed-background \"#cfcfd8\" :radius 6 :on-click '(new-tab))",
    ));

    let grounds = document.of_the_class("ground").into_iter();
    let grounds = grounds.map(|ground| (ground.styled("background"), ground.is("pressed")));
    let wanted = [("#cfcfd8", true), ("#f3f3f5", false), ("#dedee4", false)];
    assert_eq!(
        grounds.collect::<Vec<_>>(),
        wanted.map(|(color, is_pressed)| (color.to_owned(), is_pressed))
    );
    let pressed = the_only(document.of_the_class("pressed"));
    assert_eq!(pressed.area, document.elements[0].area);
    assert_eq!(pressed.styled("border-radius"), "6px");
    assert!(document.elements[0].is("takes-a-click"));
    let shown = format!("{PRESSED_NODE}>.pressed");
    assert_eq!(document.ruled(&shown, "display"), "block");
    assert_eq!(
        document.ruled(&format!("{shown}~.ground"), "display"),
        "none"
    );
}

#[test]
fn a_node_without_a_command_takes_no_press() {
    let document = node((
        "document-no-press",
        "(row :hover-background \"#dedee4\" :pressed-background \"#cfcfd8\")",
    ));

    assert_eq!(document.of_the_class("takes-a-click").len(), 0);
}

#[test]
fn a_label_is_the_name_of_its_node() {
    let document = node((
        "document-label",
        "(row :label \"결제, 허락 필요\" (text :label \"\" \"a\") (text \"b\"))",
    ));

    assert_eq!(document.names(), ["결제, 허락 필요"]);
    assert_eq!(
        document.elements[0].name.as_deref(),
        Some("결제, 허락 필요")
    );
}

#[test]
fn a_turning_sign_stands_still_in_its_color_and_size() {
    let sign = "(row (turning-sign :width 14 :size 12 :color \"#ff0000\"))";

    let text = drawn(("document-sign", &example_with(sign)), &["줄"]);

    let document = ReadDocument::of(&text);
    let sign = the_only(document.of_the_class("sign"));
    assert_eq!(sign.area, area((1.0, 0.0), (12.0, 12.0)));
    assert_eq!(sign.styled("border-width"), "1.5px");
    assert_eq!(sign.styled("border-color"), "transparent #ff0000 #ff0000");
    assert_eq!(document.ruled(".sign", "border-radius"), "50%");
    for moving in ["animation", "transition", "@keyframes"] {
        assert!(!text.contains(moving), "{moving}");
    }
}

#[test]
fn the_terminals_of_a_window_are_filled_and_hold_no_text() {
    let init = "(set-options! :light-colors (table :background \"#ffffff\")
                              :dark-colors (table :background \"#1c1c1e\"))
                (define-window-example \"창\" (table :tabs (list (table :drawer #t))))";
    for (appearance, background) in [("light", "#ffffff"), ("dark", "#1c1c1e")] {
        let document = document_of(
            ("document-terminals", init),
            &["--appearance", appearance, "창"],
        );

        let grounds = document.styled("background", background).into_iter();
        let grounds: Vec<Area> = grounds.map(|ground| ground.seen).collect();
        let of_the_agent = area((200.0, 30.0), (1_000.0, 462.0));
        let of_the_drawer = area((200.0, 492.0), (1_000.0, 308.0));
        assert_eq!(grounds, [of_the_agent, of_the_drawer], "{appearance}");
        let list_and_bar = document.of_the_class("text").into_iter();
        for text in list_and_bar {
            let is_in_a_terminal = text.area.x >= 200.0 && text.area.y >= 30.0;
            assert!(!is_in_a_terminal, "{text:?}");
        }
    }
}

#[test]
fn a_terminal_with_a_background_of_its_own_is_filled_with_that_of_the_terminals() {
    let window = window_with(
        "(column (agent-terminal :grow 1 :background \"#dcdce2\")
                 (drawer :height 200 :background \"#dcdce2\"))",
    );
    let init = format!(
        "(set-options! :light-colors (table :background \"#ffffff\"))
         {window}
         (define-window-example \"창\" (table :tabs (list (table :drawer #t))))"
    );

    let document = document_of(("document-own-ground", &init), &["창"]);

    let grounds = document.of_the_class("ground").into_iter();
    let grounds: Vec<String> = grounds.map(|ground| ground.styled("background")).collect();
    assert_eq!(grounds, ["#ffffff", "#ffffff"]);
}

#[test]
fn a_terminal_region_is_not_rounded_to_whole_cells() {
    let home = Home::named("document-cells");
    let view = "(table :window (table :width 1201 :height 801))";
    home.write(
        "init.scm",
        &format!("(define-window-example \"창\" {view})"),
    );

    let output = draw_with(&shipped_by_hanji(), (&home, &["창"]));

    let document = ReadDocument::of(&printed(&output));
    let background = document.ruled("body", "background");
    let agent = the_only(document.styled("background", &background));
    assert_eq!(agent.seen, area((240.0, 0.0), (961.0, 801.0)));
}

#[test]
fn a_list_that_is_longer_than_its_region_is_shown_from_its_first_row() {
    let home = Home::named("document-list");
    home.write(
        "init.scm",
        "(define-window-example \"창\"
           (table :tabs (map (lambda (place) (table)) (iota 64))
                  :selected 64
                  :window (table :height 320)))",
    );

    let output = draw_with(&shipped_by_hanji(), (&home, &["창"]));

    let document = ReadDocument::of(&printed(&output));
    let rows = document.elements.iter();
    let rows: Vec<&Element> = rows
        .filter(|element| {
            let name = element.name.as_deref().unwrap_or_default();
            name.starts_with("탭 ")
        })
        .collect();
    let names = rows.iter().filter_map(|row| row.name.as_deref());
    let names: Vec<&str> = names.collect();
    assert_eq!(names, ["탭 1", "탭 2", "탭 3", "탭 4", "탭 5"]);
    let last = rows.last().unwrap();
    assert_eq!(last.area.height, 46.0);
    assert_eq!(last.seen.y + last.seen.height, 272.0);
    assert!(last.seen.height < last.area.height, "{last:?}");
}

#[test]
fn the_document_of_each_default_example_loads_nothing() {
    let home = Home::named("document-loads");
    let shipped = shipped_by_hanji();
    let list = printed(&draw_with(&shipped, (&home, &["--list"])));
    for (name, appearance) in list
        .lines()
        .flat_map(|name| ["light", "dark"].map(|appearance| (name, appearance)))
    {
        let arguments = ["--appearance", appearance, name];

        let document = printed(&draw_with(&shipped, (&home, &arguments)));

        assert_it_has_only_its_elements(&document);
        for loads in ["src", "href", "url", "http", "//", "@import", "@font-face"] {
            assert!(!document.contains(loads), "{name}: {loads}");
        }
        assert_eq!(ReadDocument::of(&document).title, name);
    }
}

#[test]
fn a_document_says_its_encoding_before_its_title() {
    let home = Home::named("document-encoding");
    home.write("init.scm", &example_with("(text \"결제\")"));

    let bytes = draw_with(&shipped_by_hanji(), (&home, &["줄"])).out;

    let document = String::from_utf8(bytes).unwrap();
    let encoding = document.find("<meta charset=\"utf-8\">").unwrap();
    let title = document.find("<title>줄</title>").unwrap();
    assert!(encoding < title);
    assert_eq!(ReadDocument::of(&document).texts(), ["결제"]);
}

#[test]
fn a_string_with_markup_stays_a_string() {
    let script = "<script>alert(1)</script>";
    let picture = "\"><img src=x>";
    let name = "줄</title><img src=x>&lt;";
    let written = |text: &str| text.replace('"', "\\\"");
    let node = format!(
        "(column (row :label \"{script}\" (text \"{picture}\"))
                 (row :label \"{picture}\" (text \"{script}\")))",
        picture = written(picture)
    );
    let init = example_with(&node).replacen('줄', name, 1);

    let text = drawn(("document-markup", &init), &[name]);

    assert_it_has_only_its_elements(&text);
    let document = ReadDocument::of(&text);
    assert_eq!(document.title, name);
    assert_eq!(document.texts(), [picture, script]);
    assert_eq!(document.names(), [script, picture]);
}

#[test]
fn a_family_with_markup_adds_no_element_and_no_rule() {
    let example = example_with("(text :font :terminal \"결제\")");
    let init = format!(
        "(set-options! :font-families
           '(\"x</style><script>alert(1)</script>\" \"x;}} body {{display:none\")) {example}"
    );

    let text = drawn(("document-family", &init), &["줄"]);

    assert_it_has_only_its_elements(&text);
    let document = ReadDocument::of(&text);
    let without_a_family = document_of(("document-no-family", &example), &["줄"]);
    assert_eq!(document.selectors(), without_a_family.selectors());
    let families = document.ruled(".terminal", "font-family");
    let second = r#","x\3b \7d  body \7b display\3a none","#;
    assert!(families.contains(second), "{families}");
    assert_eq!(document.texts(), ["결제"]);
}

#[test]
fn a_group_is_cut_at_its_area_and_a_field_is_not_shown() {
    let whole = area((0.0, 0.0), (240.0, 60.0));
    let group = area((20.0, 10.0), (100.0, 30.0));
    let field = Shape::Field(Field {
        area: whole,
        look: TextLook {
            is_in_the_font_of_the_terminal: false,
            is_bold: false,
            size: 13.0,
        },
        color: BLACK,
        color_of_the_cursor: BLACK,
        color_of_the_selection: BLACK,
        has_the_cursor_before_the_selection: false,
        before: "결제".to_owned(),
        selected: String::new(),
        composition: String::new(),
        after: String::new(),
    });
    let fill = Shape::Fill {
        area: whole,
        radius: 0.0,
        color: Color {
            alpha: 0x80,
            ..BLACK
        },
    };
    let document = Document {
        title: "줄".to_owned(),
        size: Size {
            width: 240.0,
            height: 60.0,
        },
        background: BLACK,
        families: Vec::new(),
        node: Some(DrawnNode {
            area: whole,
            label: None,
            takes_a_click: false,
            ground: Ground::default(),
            shapes: vec![
                field,
                Shape::Group {
                    area: group,
                    shapes: vec![fill],
                },
            ],
            inside: Vec::new(),
        }),
    };

    let text = document.to_string();

    assert!(!text.contains("결제"));
    let read = ReadDocument::of(&text);
    let fill = the_only(read.styled("background", "#00000080"));
    assert_eq!((fill.area, fill.seen), (whole, group));
}
