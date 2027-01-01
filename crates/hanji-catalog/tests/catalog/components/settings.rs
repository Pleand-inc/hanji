#![cfg(test)]

use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::{Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::{Node, NodeKind, PlaceName};

use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, children_of, color, drawn_in, order, plan_in,
    shipped_with_the_node,
};
use crate::world::FILE_OF_MACOS;

const PLACE: (u16, u16) = (960, 1152);
const LOW_PLACE: (u16, u16) = (960, 320);
const NARROW_PLACE: (u16, u16) = (240, 320);
const GROUPS: [(&str, &[&str]); 4] = [
    ("시작", &["시작 폴더", "꺼진 탭", "최대화해서 열기", "알림"]),
    (
        "모양",
        &[
            "글꼴",
            "글자 크기",
            "배경의 진하기",
            "커서 모양",
            "커서 깜빡임",
            "굵은 글자 밝게",
        ],
    ),
    ("입력", &["선택하면 복사", "Option 키"]),
    ("직접 만들기", &["Claude에게 맡기기", "설정 파일"]),
];
const ROWS_OF_THE_OPTIONS: usize = 12;
const REFUSED: &str = "시스템 설정의 알림에서 hanji를 켜 주세요";
const REFUSED_ON_WINDOWS: &str = "Windows 설정의 알림에서 hanji를 켜 주세요";
const FILE_OF_WINDOWS: &str = include_str!("../../../../../configuration/windows/system.scm");
const VIEW: &str = "(view-of '() #f appearance)";
const FAR_DOWN: f32 = 100_000.0;

#[derive(Clone, PartialEq, Debug)]
struct SettingRow {
    area: Area,
    name: String,
    words: String,
    beside_the_lines: Vec<String>,
    labels: Vec<String>,
    commands: Vec<String>,
}

struct Group {
    title: Drawn,
    sample: Option<Drawn>,
    card: Drawn,
    rows: Vec<SettingRow>,
    lines_under_the_rows: Vec<Option<Color>>,
}

struct Settings {
    plan: Plan,
    drawn: Vec<Drawn>,
}

fn texts_in(drawn: &[Drawn]) -> Vec<String> {
    let texts = drawn.iter();
    let texts = texts.filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)));
    texts.map(|text| text.text().text).collect()
}

fn row_of(drawn: &[Drawn]) -> SettingRow {
    let parts = children_of(drawn);
    let (lines, beside_the_lines) = (parts[1], &parts[2..]);
    let mut texts = texts_in(lines).into_iter();
    let targets = drawn.iter().filter(|drawn| drawn.node.on_click.is_some());
    SettingRow {
        area: drawn[0].area,
        name: texts.next().unwrap(),
        words: texts.next().unwrap_or_default(),
        beside_the_lines: texts_in(&beside_the_lines.concat()),
        labels: targets
            .clone()
            .filter_map(|target| target.node.label.clone())
            .collect(),
        commands: targets
            .filter_map(|target| Some(target.node.on_click.clone()?.command))
            .collect(),
    }
}

fn group_of(drawn: &[Drawn]) -> Group {
    let parts = children_of(drawn);
    let (title, sample, card) = match parts.as_slice() {
        [[title], card] => (title, None, card),
        [[title], [sample], card] => (title, Some(sample.clone()), card),
        _ => panic!("{drawn:?}"),
    };
    let around_the_rows = children_of(card);
    Group {
        title: title.clone(),
        sample,
        card: card[0].clone(),
        rows: around_the_rows
            .iter()
            .map(|around| row_of(&around[1..]))
            .collect(),
        lines_under_the_rows: around_the_rows
            .iter()
            .map(|around| around[0].node.style.borders.bottom)
            .collect(),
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

    fn column(&self) -> &[Drawn] {
        let region = children_of(&self.drawn)[0];
        children_of(region)[0]
    }

    fn head(&self) -> &[Drawn] {
        children_of(self.column())[0]
    }

    fn groups(&self) -> Vec<Group> {
        let below_the_column = children_of(self.column()).into_iter();
        below_the_column.skip(1).map(group_of).collect()
    }

    fn rows(&self) -> Vec<SettingRow> {
        let groups = self.groups().into_iter();
        groups.flat_map(|group| group.rows).collect()
    }

    fn row(&self, name: &str) -> SettingRow {
        let mut rows = self.rows().into_iter();
        rows.find(|row| row.name == name).unwrap()
    }

    fn placed(&self, scrolls: &Scrolls, is_wanted: impl Fn(&Node) -> bool) -> Vec<Placed> {
        let placed = self.plan.layout(scrolls).placed.into_iter();
        placed
            .filter(|placed| is_wanted(self.plan.node(placed.node).unwrap()))
            .collect()
    }

    fn scrolled_to_the_end(&self, at: Point) -> Scrolls {
        let mut scrolls = Scrolls::default();
        let layout = self.plan.layout(&scrolls);
        assert!(scrolls.turn(&layout, (at, FAR_DOWN)));
        scrolls
    }
}

fn is_a_card(node: &Node) -> bool {
    node.style.background == Some(color(0xf6_f6f8))
}

fn is_a_target(node: &Node) -> bool {
    node.on_click.is_some()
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

fn end_of(area: Area) -> f32 {
    area.x + area.width
}

fn lower_edge_of(area: Area) -> f32 {
    area.y + area.height
}

#[test]
fn every_free_option_but_the_relay_and_the_two_ways_beside_them_have_a_row_that_is_whole() {
    let settings = Settings::built("free-options", PLACE);

    let rows = settings.rows();
    assert_eq!(rows.len(), 14);
    for card in settings.placed(&Scrolls::default(), is_a_card) {
        assert_eq!(card.seen, Some(card.area));
    }
    assert_eq!(settings.row("알림").labels, ["알림, 켬"]);
    assert_eq!(settings.row("글자 크기").beside_the_lines, ["−", "14", "+"]);
    let with_a_second_line = rows[..ROWS_OF_THE_OPTIONS].iter();
    let with_a_second_line = with_a_second_line.filter(|row| !row.words.is_empty());
    let told: Vec<(&str, &str)> = with_a_second_line
        .map(|row| (row.name.as_str(), row.words.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            ("시작 폴더", "새 탭이 여기에서 열려요"),
            ("꺼진 탭", "hanji를 다시 켰을 때"),
        ]
    );
}

#[test]
fn the_settings_are_one_column_in_the_middle_of_a_page_of_their_own_colour() {
    let settings = Settings::built("free-options", PLACE);

    let whole = &settings.drawn[0];
    assert_eq!(whole.area, area((0.0, 0.0), (960.0, 1152.0)));
    assert_eq!(whole.node.style.background, Some(color(0xff_ffff)));
    let column = settings.column()[0].area;
    assert_eq!((column.x, column.y, column.width), (180.0, 24.0, 600.0));
}

#[test]
fn the_head_holds_the_title_and_the_small_button_that_closes_the_settings() {
    let settings = Settings::built("free-options", PLACE);

    let [whole, title, close, sign] = settings.head() else {
        panic!("{:?}", settings.head());
    };
    let shown = title.text();
    assert_eq!((shown.text.as_str(), shown.size), ("설정", 24.0));
    assert!(shown.is_bold);
    assert_eq!(shown.color, Some(color(0x1d_1d1f)));
    assert_near(title.area.x, 180.0);
    assert_eq!((close.area.width, close.area.height), (28.0, 32.0));
    assert_near(end_of(close.area), 780.0);
    assert_eq!(sign.text().text, "✕");
    assert_eq!(close.node.label.as_deref(), Some("닫기"));
    assert_eq!(close.node.on_click, Some(order("close-settings", None)));
    let first_title = &settings.groups()[0].title;
    assert_near(first_title.area.y, lower_edge_of(whole.area) + 24.0);
}

#[test]
fn the_rows_stand_in_four_groups_under_their_titles() {
    let settings = Settings::built("free-options", PLACE);

    let groups = settings.groups();

    assert_eq!(groups.len(), GROUPS.len());
    for (group, (title, names)) in groups.iter().zip(GROUPS) {
        let shown = group.title.text();
        assert_eq!((shown.text.as_str(), shown.size), (title, 13.0));
        assert!(shown.is_bold, "{title}");
        assert_eq!(shown.color, Some(color(0x1d_1d1f)), "{title}");
        assert_near(group.title.area.x, group.card.area.x);
        let in_the_group = group.rows.iter().map(|row| row.name.as_str());
        assert_eq!(in_the_group.collect::<Vec<_>>(), names, "{title}");
    }
}

#[test]
fn the_cards_stand_under_their_titles_and_the_rows_under_each_other() {
    let groups = Settings::built("free-options", PLACE).groups();

    assert_near(groups[0].card.area.height, 208.0);
    for group in &groups {
        let card = group.card.area;
        assert_eq!((card.x, card.width), (180.0, 600.0));
        let above_the_card = group.sample.as_ref().unwrap_or(&group.title);
        assert_near(card.y, lower_edge_of(above_the_card.area) + 8.0);
        let mut from_the_top = card.y;
        for row in &group.rows {
            let wanted = area((180.0, from_the_top), (600.0, 52.0));
            assert_eq!(row.area, wanted, "{}", row.name);
            from_the_top += 52.0;
        }
        assert_near(lower_edge_of(card), from_the_top);
    }
    for both in groups.windows(2) {
        assert_near(
            both[1].title.area.y,
            lower_edge_of(both[0].card.area) + 24.0,
        );
    }
}

#[test]
fn the_sample_stands_under_the_title_of_the_look_alone_in_each_state() {
    for options in ["free-options", "options-of-the-default"] {
        let groups = Settings::built(options, PLACE).groups();
        let samples = groups.iter().map(|group| group.sample.as_ref());
        let samples: Vec<Option<&Drawn>> = samples.collect();

        let [None, Some(sample), None, None] = samples.as_slice() else {
            panic!("{samples:?}");
        };
        assert_eq!(sample.node.kind, NodeKind::Place(PlaceName::TerminalSample));
        let under_the_title = lower_edge_of(groups[1].title.area) + 8.0;
        assert_eq!((sample.area.x, sample.area.width), (180.0, 600.0));
        assert_near(sample.area.y, under_the_title);
        assert_near(sample.area.height, 104.0);
    }
}

#[test]
fn the_sample_has_round_corners_an_edge_and_a_ground_that_no_terminal_has() {
    let shipped = shipped_with_the_node("(sample-of-terminal (look-in appearance))", (600, 104));

    for (appearance, edge, ground) in [
        (Appearance::Light, 0xcf_cfd6, 0x2f_6bdb),
        (Appearance::Dark, 0x3f_3f46, 0x33_69cf),
    ] {
        let drawn = drawn_in(&plan_in(&shipped, NAME_OF_THE_EXAMPLE, appearance));

        let sample = drawn.last().unwrap();
        let style = &sample.node.style;
        assert_eq!((style.radius, style.padding), (10.0, 16.0));
        assert_eq!(style.background, Some(color(ground)));
        assert_eq!(style.borders.around, Some(color(edge)));
        assert_eq!(sample.node.on_click, None);
    }
}

#[test]
fn a_line_stands_under_each_row_of_a_group_but_the_last() {
    let edge = Some(color(0xcf_cfd6));

    for group in Settings::built("free-options", PLACE).groups() {
        let (last, above_it) = group.lines_under_the_rows.split_last().unwrap();
        assert_eq!(*last, None, "{:?}", group.title);
        assert!(
            above_it.iter().all(|line| *line == edge),
            "{:?}",
            group.title
        );
    }
}

#[test]
fn a_group_is_a_raised_surface_with_an_edge_and_round_corners_in_each_appearance() {
    let node = format!("(settings-of {VIEW} free-options)");
    let shipped = shipped_with_the_node(&node, PLACE);

    for (appearance, background, edge) in [
        (Appearance::Light, 0xf6_f6f8, 0xcf_cfd6),
        (Appearance::Dark, 0x22_2226, 0x3f_3f46),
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
fn a_narrow_window_shows_each_control_whole_and_scrolls_the_head_with_the_rows() {
    let settings = Settings::built("free-options", NARROW_PLACE);

    let column = settings.column()[0].area;
    assert_eq!((column.x, column.y, column.width), (24.0, 24.0, 192.0));
    for target in settings.placed(&Scrolls::default(), is_a_target) {
        assert!(target.area.x >= 24.0, "{target:?}");
        assert!(end_of(target.area) <= 216.0, "{target:?}");
    }
    let scrolls = settings.scrolled_to_the_end(Point { x: 100.0, y: 200.0 });
    let is_the_close_button = |node: &Node| node.label.as_deref() == Some("닫기");
    let close = settings.placed(&scrolls, is_the_close_button);
    assert_eq!(close[0].seen, None);
}

#[test]
fn the_wheel_beside_the_column_scrolls_to_the_last_row_too() {
    let settings = Settings::built("free-options", LOW_PLACE);

    for x in [40.0, 480.0, 920.0] {
        let scrolls = settings.scrolled_to_the_end(Point { x, y: 200.0 });

        let last = settings.placed(&scrolls, is_a_card).pop().unwrap();
        assert_near(lower_edge_of(last.area), 296.0);
    }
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
            assert_eq!(row.beside_the_lines, Vec::<String>::new());
            assert_eq!(row.commands, Vec::<String>::new());
        } else {
            assert_eq!(*row, free);
        }
    }
}

#[test]
fn a_folder_and_a_font_that_a_file_sets_open_nothing() {
    for (name, option, value, words) in [
        (
            "시작 폴더",
            ":new-tab-folder",
            "\"~/work\"",
            "hanjirc에서 정한 값이에요: ~/work",
        ),
        (
            "글꼴",
            ":font-families",
            "'(\"Monaco\" \"Apple SD Gothic Neo\")",
            "hanjirc에서 정한 값이에요: Monaco",
        ),
    ] {
        let changed = format!("(put (put option :set-in \"hanjirc\") :value {value})");

        let row = row_with(name, (option, &changed));

        assert_eq!(row.words, words);
        assert_eq!(row.beside_the_lines, Vec::<String>::new(), "{name}");
        assert_eq!(row.commands, Vec::<String>::new(), "{name}");
    }
}

#[test]
fn the_default_configuration_leaves_the_two_ways_beside_the_options_alone() {
    let settings = Settings::built("options-of-the-default", PLACE);

    for (name, words) in [
        ("알림", "기본 설정을 쓰고 있어요: 켬"),
        ("꺼진 탭", "기본 설정을 쓰고 있어요: 볼 때 시작"),
    ] {
        assert_eq!(settings.row(name).words, words);
    }
    let rows = settings.rows();
    let (of_the_options, beside_them) = rows.split_at(ROWS_OF_THE_OPTIONS);
    for row in of_the_options {
        assert_eq!(row.beside_the_lines, Vec::<String>::new(), "{}", row.name);
        assert_eq!(row.commands, Vec::<String>::new(), "{}", row.name);
    }
    for row in beside_them {
        assert_eq!(row.commands.len(), 1, "{}", row.name);
    }
}

#[test]
fn refused_notifications_are_told_while_they_are_on() {
    for (value, words, label) in [("#t", REFUSED, "알림, 켬"), ("#f", "", "알림, 끔")] {
        let changed = format!("(put (put option :refused #t) :value {value})");

        let row = row_with("알림", (":notifications", &changed));

        assert_eq!(row.words, words, "{value}");
        assert_eq!(row.labels, [label], "{value}");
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
        assert_eq!(row.labels, Vec::<String>::new(), "{value} {set_in}");
    }
}

#[test]
fn a_value_is_told_in_the_second_line_when_no_choice_stands_for_it() {
    for (value, words, chosen) in [
        ("0.85", "85%", None),
        ("0.9", "", Some("배경의 진하기, 90%, 고름")),
    ] {
        let changed = format!("(put option :value {value})");

        let row = row_with("배경의 진하기", (":opacity", &changed));

        assert_eq!(row.words, words, "{value}");
        assert_eq!(row.beside_the_lines, ["100%", "90%", "80%"]);
        let mut labels = row.labels.iter();
        let found = labels.find(|label| label.ends_with("고름"));
        assert_eq!(found.map(String::as_str), chosen, "{value}");
    }
}

#[test]
fn the_folder_is_shown_as_it_is_and_the_fonts_by_the_first() {
    let folder = "(put option :value \"~/work\")";
    let fonts = "(put option :value '(\"Monaco\" \"Apple SD Gothic Neo\"))";

    let of_the_folder = row_with("시작 폴더", (":new-tab-folder", folder));
    let of_the_fonts = row_with("글꼴", (":font-families", fonts));

    assert_eq!(of_the_folder.words, "새 탭이 여기에서 열려요");
    assert_eq!(of_the_folder.beside_the_lines, ["~/work", "›"]);
    assert_eq!(of_the_fonts.words, "");
    assert_eq!(of_the_fonts.beside_the_lines, ["Monaco", "›"]);
}

#[test]
fn the_row_of_the_file_names_the_first_file_wherever_it_lies() {
    for path in [
        "~/.config/hanji/init.scm",
        "~/AppData/Roaming/hanji/init.scm",
    ] {
        let view = format!("(put {VIEW} :first-file \"{path}\")");

        let settings = Settings::on(FILE_OF_WINDOWS, (&view, "free-options"), PLACE);

        let row = settings.row("설정 파일");
        assert_eq!(row.words, "Lisp로 직접 바꿔요. 저장하면 바로 적용돼요");
        assert_eq!(row.beside_the_lines, ["init.scm", "›"], "{path}");
    }
}

#[test]
fn windows_has_each_row_but_the_one_of_the_option_key() {
    let settings = Settings::on(FILE_OF_WINDOWS, (VIEW, "free-options"), PLACE);

    let on_windows = settings.rows().into_iter().map(|row| row.name);
    let names = GROUPS.into_iter().flat_map(|(_, names)| names);
    let names = names.filter(|name| **name != "Option 키");
    assert_eq!(
        on_windows.collect::<Vec<_>>(),
        names.copied().collect::<Vec<_>>()
    );
    let groups = settings.groups();
    assert_near(groups[2].card.area.height, 52.0);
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
    let none_is_set = (":font-families", "(put option :value '())");
    for (system, font) in [(FILE_OF_MACOS, "Menlo"), (FILE_OF_WINDOWS, "Cascadia Mono")] {
        let row_in = |options: &str| {
            let options = changed_in(options, none_is_set);
            Settings::on(system, (VIEW, &options), PLACE).row("글꼴")
        };

        assert_eq!(row_in("free-options").beside_the_lines, [font, "›"]);
        assert_eq!(
            row_in("options-of-the-default").words,
            format!("기본 설정을 쓰고 있어요: {font}")
        );
    }
}

#[test]
fn each_row_that_opens_something_shows_its_value_and_runs_its_command() {
    let settings = Settings::built("free-options", PLACE);

    for (name, words, value, command) in [
        (
            "시작 폴더",
            "새 탭이 여기에서 열려요",
            "~/",
            "choose-new-tab-folder",
        ),
        ("글꼴", "", "Menlo", "choose-font-family"),
        (
            "Claude에게 맡기기",
            "화면, 명령, 단축키를 말로 바꿔요",
            "새 탭에서 열기",
            "open-settings-agent",
        ),
        (
            "설정 파일",
            "Lisp로 직접 바꿔요. 저장하면 바로 적용돼요",
            "init.scm",
            "open-settings-file",
        ),
    ] {
        let row = settings.row(name);
        assert_eq!(row.words, words, "{name}");
        assert_eq!(row.beside_the_lines, [value, "›"], "{name}");
        assert_eq!(row.labels, [format!("{name}, {value}")]);
        assert_eq!(row.commands, [command], "{name}");
    }
}
