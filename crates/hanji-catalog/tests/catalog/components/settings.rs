#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::{Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::{Length, Node, NodeKind};

use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn_in, order, plan_in,
    shipped_with_the_node,
};
use crate::world::FILE_OF_MACOS;

const PLACE: (u16, u16) = (960, 800);
const LOW_PLACE: (u16, u16) = (240, 320);
const ROWS_OF_THE_OPTIONS: usize = 12;
const NAMES_IN_THE_FIRST_GROUP: [&str; 4] =
    ["새 탭의 폴더", "꺼진 탭 시작", "알림", "시작할 때 최대화"];
const NAMES_IN_THE_SECOND_GROUP: [&str; 6] = [
    "글꼴",
    "글자 크기",
    "배경의 진하기",
    "커서 모양",
    "커서 깜빡임",
    "굵은 글자 밝게",
];
const NAMES_IN_THE_THIRD_GROUP: [&str; 2] = ["선택하면 복사", "Option 키"];
const NAMES_IN_THE_FOURTH_GROUP: [&str; 2] = ["설정 파일", "에이전트에게 맡기기"];
const HEIGHT_OF_A_ROW: Length = Length::Points(46.0);
const REFUSED: &str = "시스템 설정의 알림에서 hanji를 켜 주세요";
const REFUSED_ON_WINDOWS: &str = "Windows 설정의 알림에서 hanji를 켜 주세요";
const FILE_OF_WINDOWS: &str = include_str!("../../../../../configuration/windows/system.scm");
const VIEW: &str = "(view-of '() #f appearance)";
const FAR_DOWN: f32 = 100_000.0;

#[derive(Clone, PartialEq, Debug)]
struct Control {
    words: String,
    is_chosen: bool,
    area: Area,
    command: Order,
}

#[derive(Clone, PartialEq, Debug)]
struct SettingRow {
    area: Area,
    name: String,
    words: String,
    controls: Vec<Control>,
}

#[derive(Debug)]
struct Group {
    whole: Drawn,
    rows: Vec<SettingRow>,
    lines_under_the_rows: Vec<Option<Color>>,
}

struct Settings {
    plan: Plan,
    drawn: Vec<Drawn>,
}

fn is_a_row(node: &Node) -> bool {
    node.style.height == Some(HEIGHT_OF_A_ROW)
}

fn control_of(both: &[Drawn]) -> Option<Control> {
    let [control, words] = both else {
        panic!("{both:?}");
    };
    let command = control.node.on_click.clone()?;
    let words = words.text();
    Some(Control {
        words: words.text,
        is_chosen: words.is_bold,
        area: control.area,
        command,
    })
}

fn row_of(drawn: &[Drawn]) -> SettingRow {
    let [whole, lines, below @ ..] = drawn else {
        panic!("{drawn:?}");
    };
    let (texts, beside_the_lines) = below.split_at(lines.node.children.len());
    let mut texts = texts.iter().map(|text| text.text().text);
    SettingRow {
        area: whole.area,
        name: texts.next().unwrap(),
        words: texts.next().unwrap_or_default(),
        controls: beside_the_lines.windows(2).filter_map(control_of).collect(),
    }
}

fn rows_in(drawn: &[Drawn]) -> Vec<SettingRow> {
    let of_each = drawn.chunk_by(|_, next| !is_a_row(&next.node));
    of_each.skip(1).map(row_of).collect()
}

fn is_a_group(drawn: &Drawn) -> bool {
    drawn.node.style.background == Some(color(0xfb_fbfc))
}

fn group_of(drawn: &[Drawn]) -> Group {
    let above_the_rows = drawn.windows(2).filter(|both| is_a_row(&both[1].node));
    Group {
        whole: drawn[0].clone(),
        rows: rows_in(drawn),
        lines_under_the_rows: above_the_rows
            .map(|both| both[0].node.style.borders.bottom)
            .collect(),
    }
}

impl Group {
    fn names(&self) -> Vec<&str> {
        self.rows.iter().map(|row| row.name.as_str()).collect()
    }
}

impl Settings {
    fn built(options: &str, place: (u16, u16)) -> Self {
        Self::on(FILE_OF_MACOS, (VIEW, options), place)
    }

    fn on(system: &str, (view, options): (&str, &str), place: (u16, u16)) -> Self {
        let node = format!("(settings-of {view} {options})");
        let shipped = shipped_with_the_node(&node, place)
            .with_the_text("system.scm", system)
            .unwrap();
        let plan = plan_in(&shipped, NAME_OF_THE_EXAMPLE, Appearance::Light);
        Self {
            drawn: drawn_in(&plan),
            plan,
        }
    }

    fn rows(&self) -> Vec<SettingRow> {
        rows_in(&self.drawn)
    }

    fn groups(&self) -> Vec<Group> {
        let of_each = self.drawn.chunk_by(|_, next| !is_a_group(next));
        of_each.skip(1).map(group_of).collect()
    }

    fn row(&self, name: &str) -> SettingRow {
        let mut rows = self.rows().into_iter();
        rows.find(|row| row.name == name).unwrap()
    }

    fn placed_rows(&self, scrolls: &Scrolls) -> Vec<Placed> {
        let placed = self.plan.layout(scrolls).placed.into_iter();
        placed
            .filter(|placed| is_a_row(self.plan.node(placed.node).unwrap()))
            .collect()
    }
}

fn changed_in(options: &str, (option, changed): (&str, &str)) -> String {
    format!(
        "(map (lambda (option)
                (if (eq? (get option :option) {option}) {changed} option))
              {options})"
    )
}

fn row_with(name: &str, change: (&str, &str)) -> SettingRow {
    Settings::built(&changed_in("free-options", change), PLACE).row(name)
}

fn words_of_the_controls(row: &SettingRow) -> Vec<&str> {
    let controls = row.controls.iter();
    controls.map(|control| control.words.as_str()).collect()
}

fn chosen_in(row: &SettingRow) -> Vec<&str> {
    let controls = row.controls.iter();
    controls
        .filter(|control| control.is_chosen)
        .map(|control| control.words.as_str())
        .collect()
}

#[test]
fn every_free_option_but_the_relay_and_the_two_ways_beside_them_have_a_row_that_is_whole() {
    let settings = Settings::built("free-options", PLACE);

    let rows = settings.rows();
    assert_eq!(rows.len(), 14);
    let placed = settings.placed_rows(&Scrolls::default()).into_iter();
    let are_whole = placed.map(|row| row.seen == Some(row.area));
    assert_eq!(are_whole.collect::<Vec<_>>(), [true; 14]);
    assert_eq!(chosen_in(&settings.row("알림")), ["켬"]);
    assert_eq!(settings.row("글자 크기").words, "14");
    for row in &rows[ROWS_OF_THE_OPTIONS..] {
        assert_eq!(words_of_the_controls(row), ["열기"], "{}", row.name);
    }
}

#[test]
fn the_head_stands_above_the_rows_on_the_background_of_the_panel() {
    let settings = Settings::built("free-options", PLACE);

    let [whole, _, title, close, words_to_close, ..] = settings.drawn.as_slice() else {
        panic!("{:?}", settings.drawn);
    };
    assert_eq!(whole.area, area((0.0, 0.0), (960.0, 800.0)));
    assert_eq!(whole.node.style.background, Some(color(0xf3_f3f5)));
    let shown = title.text();
    assert_eq!((shown.text.as_str(), shown.size), ("설정", 13.0));
    assert!(shown.is_bold);
    assert_eq!(shown.color, Some(color(0x1d_1d1f)));
    assert_near(title.area.x, 8.0);
    assert_eq!(close.area, area((896.0, 8.0), (56.0, 28.0)));
    assert_eq!(words_to_close.text().text, "닫기");
}

#[test]
fn the_rows_stand_in_four_groups_without_a_title() {
    let settings = Settings::built("free-options", PLACE);

    let groups = settings.groups();
    let names: Vec<Vec<&str>> = groups.iter().map(Group::names).collect();
    assert_eq!(
        names,
        [
            NAMES_IN_THE_FIRST_GROUP.as_slice(),
            &NAMES_IN_THE_SECOND_GROUP,
            &NAMES_IN_THE_THIRD_GROUP,
            &NAMES_IN_THE_FOURTH_GROUP,
        ]
    );
    let above_the_rows = settings.drawn.iter();
    let above_the_rows = above_the_rows.take_while(|drawn| !is_a_row(&drawn.node));
    let texts = above_the_rows.filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)));
    let texts: Vec<String> = texts.map(|text| text.text().text).collect();
    assert_eq!(texts, ["설정", "닫기"]);
    let mut regions = settings.drawn.iter();
    let region = regions.find(|drawn| drawn.node.kind == NodeKind::Scroll);
    assert_eq!(region.unwrap().node.children.len(), groups.len());
    for group in &groups {
        assert_eq!(group.whole.node.children.len(), group.rows.len());
    }
}

#[test]
fn the_groups_stand_16_points_apart_and_their_rows_under_each_other() {
    let groups = Settings::built("free-options", PLACE).groups();

    let areas: Vec<Area> = groups.iter().map(|group| group.whole.area).collect();
    assert_eq!(
        areas,
        [
            area((8.0, 52.0), (944.0, 196.0)),
            area((8.0, 264.0), (944.0, 288.0)),
            area((8.0, 568.0), (944.0, 104.0)),
            area((8.0, 688.0), (944.0, 104.0)),
        ]
    );
    for group in &groups {
        let mut from_the_top = group.whole.area.y + 6.0;
        for row in &group.rows {
            let wanted = area((14.0, from_the_top), (932.0, 46.0));
            assert_eq!(row.area, wanted, "{}", row.name);
            from_the_top += 46.0;
        }
    }
}

#[test]
fn a_line_stands_under_each_row_of_a_group_but_the_last() {
    let edge = Some(color(0xcf_cfd6));

    let groups = Settings::built("free-options", PLACE).groups();

    let lines = groups.into_iter().map(|group| group.lines_under_the_rows);
    assert_eq!(
        lines.collect::<Vec<_>>(),
        [
            vec![edge, edge, edge, None],
            vec![edge, edge, edge, edge, edge, None],
            vec![edge, None],
            vec![edge, None],
        ]
    );
}

#[test]
fn a_group_is_a_raised_surface_with_an_edge_and_round_corners_in_each_appearance() {
    let node = format!("(settings-of {VIEW} free-options)");
    let shipped = shipped_with_the_node(&node, PLACE);

    for (appearance, background, edge) in [
        (Appearance::Light, 0xfb_fbfc, 0xcf_cfd6),
        (Appearance::Dark, 0x2a_2a2e, 0x3f_3f46),
    ] {
        let plan = plan_in(&shipped, NAME_OF_THE_EXAMPLE, appearance);

        let shapes = plan.shapes(&plan.layout(&Scrolls::default()), (None, color(edge)));
        let surfaces = shapes.iter().filter_map(|shape| {
            if let Shape::Fill {
                area,
                radius,
                color: ink,
            } = shape
            {
                (*ink == color(background)).then_some((*area, *radius))
            } else {
                None
            }
        });
        let surfaces: Vec<(Area, f32)> = surfaces.collect();
        let lines = shapes.iter().filter_map(|shape| {
            if let Shape::Outline {
                area,
                radius,
                color: ink,
                ..
            } = shape
            {
                (*ink == color(edge)).then_some((*area, *radius))
            } else {
                None
            }
        });
        let around_a_surface = lines.filter(|line| surfaces.contains(line));
        assert_eq!(around_a_surface.count(), 4, "{appearance:?}");
        let radii: Vec<f32> = surfaces.iter().map(|(_, radius)| *radius).collect();
        assert_eq!(radii, [10.0; 4], "{appearance:?}");
    }
}

#[test]
fn the_rows_scroll_under_the_head_in_a_low_window() {
    let settings = Settings::built("free-options", LOW_PLACE);
    let mut scrolls = Scrolls::default();
    let layout = settings.plan.layout(&scrolls);
    let on_the_rows = Point { x: 100.0, y: 200.0 };

    assert!(scrolls.turn(&layout, (on_the_rows, FAR_DOWN)));

    let mut regions = settings.drawn.iter();
    let region = regions.find(|drawn| drawn.node.kind == NodeKind::Scroll);
    assert_eq!(region.unwrap().area, area((0.0, 44.0), (240.0, 276.0)));
    let last_row = settings.placed_rows(&scrolls).pop().unwrap();
    assert_eq!(last_row.area, area((14.0, 260.0), (212.0, 46.0)));
    assert_eq!(last_row.seen, Some(last_row.area));
    let mut sizes = Vec::new();
    for row in settings.rows() {
        for control in &row.controls {
            sizes.push((control.area.width, control.area.height));
            assert!(control.area.x + control.area.width <= 220.0);
            assert!(control.area.x >= row.area.x + 6.0, "{}", row.name);
        }
    }
    let (choices, buttons): (Vec<_>, Vec<_>) =
        sizes.into_iter().partition(|(width, _)| *width < 50.0);
    assert_eq!(choices, [(44.0, 24.0); 20]);
    assert_eq!(buttons, [(56.0, 28.0); 6]);
}

#[test]
fn an_option_that_a_file_sets_shows_the_file_and_changes_no_other_row() {
    let set_in_the_file = "(put (put option :set-in \"init.scm\") :value 15)";
    let options = changed_in("free-options", (":font-size", set_in_the_file));

    let rows = Settings::built(&options, PLACE).rows();

    for (row, free) in rows
        .iter()
        .zip(Settings::built("free-options", PLACE).rows())
    {
        if row.name == "글자 크기" {
            assert_eq!(row.words, "init.scm에서 정한 값이에요: 15");
            assert_eq!(row.controls, []);
        } else {
            assert_eq!(*row, free);
        }
    }
}

#[test]
fn the_default_configuration_leaves_the_two_ways_beside_the_options_alone() {
    let rows = Settings::built("options-of-the-default", PLACE).rows();

    assert_eq!(rows[2].words, "기본 설정을 쓰고 있어요: 켬");
    let counts = rows.iter().map(|row| row.controls.len());
    let wanted = [[0; ROWS_OF_THE_OPTIONS].as_slice(), &[1, 1]].concat();
    assert_eq!(counts.collect::<Vec<_>>(), wanted);
}

#[test]
fn refused_notifications_are_told_while_they_are_on() {
    for (value, words) in [("#t", REFUSED), ("#f", "")] {
        let changed = format!("(put (put option :refused #t) :value {value})");

        let row = row_with("알림", (":notifications", &changed));

        assert_eq!(row.words, words, "{value}");
        assert_eq!(words_of_the_controls(&row), ["켬", "끔"], "{value}");
    }
}

#[test]
fn refused_notifications_are_told_before_the_place_that_sets_them() {
    let changed = "(put option :refused #t)";
    for (value, set_in, words) in [
        ("#t", "\"init.scm\"", REFUSED),
        ("#t", ":default-configuration", REFUSED),
        ("#f", "\"init.scm\"", "init.scm에서 정한 값이에요: 끔"),
    ] {
        let changed = format!("(put (put {changed} :value {value}) :set-in {set_in})");

        let row = row_with("알림", (":notifications", &changed));

        assert_eq!(row.words, words, "{value} {set_in}");
        assert_eq!(row.controls, [], "{value} {set_in}");
    }
}

#[test]
fn a_value_is_told_in_the_second_line_when_no_choice_stands_for_it() {
    for (value, words, chosen) in [("0.85", "85%", None), ("0.9", "", Some("90%"))] {
        let changed = format!("(put option :value {value})");

        let row = row_with("배경의 진하기", (":opacity", &changed));

        assert_eq!(row.words, words, "{value}");
        assert_eq!(words_of_the_controls(&row), ["100%", "90%", "80%"]);
        let chosen: Vec<&str> = chosen.into_iter().collect();
        assert_eq!(chosen_in(&row), chosen, "{value}");
    }
}

#[test]
fn the_folder_is_shown_as_it_is_and_the_fonts_by_the_first() {
    let folder = "(put option :value \"~/work\")";
    let fonts = "(put option :value '(\"Monaco\" \"Apple SD Gothic Neo\"))";

    let of_the_folder = row_with("새 탭의 폴더", (":new-tab-folder", folder));
    let of_the_fonts = row_with("글꼴", (":font-families", fonts));

    assert_eq!(of_the_folder.words, "~/work");
    assert_eq!(of_the_fonts.words, "Monaco");
}

#[test]
fn the_row_of_the_file_shows_the_path_that_the_view_holds() {
    for path in [
        "~/.config/hanji/init.scm",
        "~/AppData/Roaming/hanji/init.scm",
    ] {
        let view = format!("(put {VIEW} :first-file \"{path}\")");

        let settings = Settings::on(FILE_OF_WINDOWS, (&view, "free-options"), PLACE);

        assert_eq!(settings.row("설정 파일").words, path);
    }
}

#[test]
fn windows_has_each_row_but_the_one_of_the_option_key() {
    let settings = Settings::on(FILE_OF_WINDOWS, (VIEW, "free-options"), PLACE);

    let groups = settings.groups();
    let names: Vec<Vec<&str>> = groups.iter().map(Group::names).collect();
    assert_eq!(
        names,
        [
            NAMES_IN_THE_FIRST_GROUP.as_slice(),
            &NAMES_IN_THE_SECOND_GROUP,
            &["선택하면 복사"],
            &NAMES_IN_THE_FOURTH_GROUP,
        ]
    );
    assert_near(groups[2].whole.area.height, 58.0);
    assert_eq!(groups[2].lines_under_the_rows, [None]);
}

#[test]
fn each_system_names_its_settings_while_it_refuses_notifications_that_are_on() {
    for (system, words) in [
        (FILE_OF_MACOS, REFUSED),
        (FILE_OF_WINDOWS, REFUSED_ON_WINDOWS),
    ] {
        for (refused, value, words) in [("#t", "#t", words), ("#t", "#f", ""), ("#f", "#t", "")] {
            let changed = format!("(put (put option :refused {refused}) :value {value})");
            let options = changed_in("free-options", (":notifications", &changed));

            let settings = Settings::on(system, (VIEW, &options), PLACE);

            assert_eq!(settings.row("알림").words, words, "{refused} {value}");
        }
    }
}

#[test]
fn the_row_of_the_font_names_the_font_of_the_system_while_none_is_set() {
    for (system, font) in [(FILE_OF_MACOS, "Menlo"), (FILE_OF_WINDOWS, "Cascadia Mono")] {
        for (options, before) in [
            ("free-options", ""),
            ("options-of-the-default", "기본 설정을 쓰고 있어요: "),
        ] {
            let none_is_set = (":font-families", "(put option :value '())");
            let options = changed_in(options, none_is_set);

            let settings = Settings::on(system, (VIEW, &options), PLACE);

            assert_eq!(settings.row("글꼴").words, format!("{before}{font}"));
        }
    }
}

#[test]
fn each_button_runs_its_command() {
    let settings = Settings::built("free-options", PLACE);

    let commands_in = |name: &str| -> Vec<(String, Order)> {
        let controls = settings.row(name).controls.into_iter();
        controls
            .map(|control| (control.words, control.command))
            .collect()
    };
    let close = &settings.drawn[3].node;
    assert_eq!(close.on_click, Some(order("close-settings", None)));
    for (name, wanted) in [
        ("새 탭의 폴더", vec![("고르기", "choose-new-tab-folder")]),
        ("글꼴", vec![("고르기", "choose-font-family")]),
        (
            "글자 크기",
            vec![("작게", "make-font-smaller"), ("크게", "make-font-larger")],
        ),
        ("설정 파일", vec![("열기", "open-settings-file")]),
        ("에이전트에게 맡기기", vec![("열기", "open-settings-agent")]),
    ] {
        let wanted: Vec<(String, Order)> = wanted
            .into_iter()
            .map(|(words, command)| (words.to_owned(), order(command, None)))
            .collect();
        assert_eq!(commands_in(name), wanted, "{name}");
    }
}
