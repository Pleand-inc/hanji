#![cfg(test)]

use std::collections::BTreeSet;
use std::time::Instant;

use hanji_configuration::command_palette::awkward_palettes;
use hanji_configuration::definitions::Order;
use hanji_configuration::layers::Layers;
use hanji_configuration::layout::{LinesOfOnePoint, NodePlace, Plan, Scrolls};
use hanji_configuration::loaded::layers_of;
use hanji_configuration::loading::{LoadingLayer, LoadingStep, ReadFiles, list_of};
use hanji_configuration::names::{LayerName, PartName};
use hanji_configuration::offers;
use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::search::Search;
use hanji_configuration::settings::Settings;
use hanji_configuration::sheet::Sheet;
use hanji_configuration::shipped::{ClaudeCommands, Shipped};
use hanji_configuration::tree::{Length, Node, NodeKind, PlaceName, TextOfANode, Tree};
use hanji_configuration::view::{Condition, StatusOfATab, View, ViewedTab};
use hanji_lisp::{Content, Data, Evaluation, Purpose, Reply, Spent, Turn};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{BlockedBy, Status};

const MOST_SLICES: usize = 100_000;
const STEPS_AT_A_TIME: usize = 10_000;
const KIBIBYTE: usize = 1_024;
const TURNING: &str = "the sign that turns";
const NEW_TAB: &str = "새 탭";
const WINDOW_WITH_THE_TAB_BAR: &str = "
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 32)
      (row :grow 1
        (agent-list :width 240)
        (agent-terminal :grow 1)))))";
const WINDOW_WITH_THREE_TABS: &str = "
(define-window-example \"창\"
  (table :tabs (list
    (table :name \"로그인\" :place \"fix-login\")
    (table :name \"결제\" :status :blocked :kind :permission)
    (table :name \"정산\"))))";
const NAMES: [(u64, &str); 3] = [(11, "로그인"), (12, "결제"), (13, "정산")];
const LINES: LinesOfOnePoint = LinesOfOnePoint {
    of_macos: 1.25,
    of_the_terminal: 1.5,
};

const NO_STATUS: Report = (None, None, false);
const IDLE: Report = (Some(Status::Idle), None, false);
const WORKING: Report = (Some(Status::Working), None, false);
const DONE: Report = (Some(Status::Done), None, false);
const SEEN_DONE: Report = (Some(Status::Done), None, true);
const ERROR: Report = (Some(Status::Error), None, false);
const SEEN_ERROR: Report = (Some(Status::Error), None, true);
const BLOCKED: Report = (Some(Status::Blocked), None, false);
const NEEDS_PERMISSION: Report = (Some(Status::Blocked), Some(BlockedBy::Permission), false);
const NEEDS_AN_ANSWER: Report = (Some(Status::Blocked), Some(BlockedBy::Question), false);
const NEEDS_A_SIGN_IN: Report = (Some(Status::Blocked), Some(BlockedBy::Auth), false);
const REPORTS: [Report; 10] = [
    NO_STATUS,
    IDLE,
    WORKING,
    DONE,
    SEEN_DONE,
    ERROR,
    BLOCKED,
    NEEDS_PERMISSION,
    NEEDS_AN_ANSWER,
    NEEDS_A_SIGN_IN,
];

type Report = (Option<Status>, Option<BlockedBy>, bool);

fn tab((number, name): (u64, &str)) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            number: TabNumber(number),
            name: name.to_owned(),
            place: String::new(),
            folder: "~/work".to_owned(),
            agent: TerminalNumber(number * 10),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: false,
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    }
}

fn that_works_in(held: ViewedTab, place_text: &str) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            place: place_text.to_owned(),
            ..held.tab
        },
        ..held
    }
}

fn that_reported(held: ViewedTab, (status, kind, was_seen): Report) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            last_report_was_seen: was_seen,
            ..held.tab
        },
        status: status.map(|status| StatusOfATab {
            status,
            kind,
            message: None,
        }),
        ..held
    }
}

fn view_of(tabs: Vec<ViewedTab>) -> View {
    View {
        selected: tabs.first().map(|held| held.tab.number),
        tabs,
        size: Size {
            width: 1_200.0,
            height: 800.0,
        },
        is_active: true,
        font_size: 14.0,
        ..View::default()
    }
}

fn view_that_shows(number: u64) -> View {
    View {
        selected: Some(TabNumber(number)),
        ..view_of(NAMES.map(tab).into())
    }
}

fn started(view: View, start: Start) -> Runtime {
    let language = offers::language().unwrap();
    let claude = ClaudeCommands::reporting_through("/hanji-holder report");
    let shipped = Shipped::with_the_default(claude);
    let mut runtime = Runtime::of((language, shipped), view, start);
    let now = Instant::now();
    for _ in 0..MOST_SLICES {
        if !runtime.has_work() && !runtime.wants_a_frame() {
            return runtime;
        }
        runtime.a_frame_is_due();
        runtime.advance(now);
    }
    panic!("the runtime does not come to rest");
}

fn plan_in(runtime: &Runtime) -> Plan {
    let view = runtime.view();
    Plan {
        trees: runtime.trees().clone(),
        size: view.size,
        is_the_drawer_open: view.is_the_drawer_open(),
        lines: LINES,
    }
}

fn plan_of(view: View) -> Plan {
    plan_in(&started(view, Start::WithTheDefault))
}

fn plan_with_the_tab_bar(view: View) -> Plan {
    let user = ReadFiles::read(&offers::language().unwrap(), |_| {
        Content::Bytes(WINDOW_WITH_THE_TAB_BAR.as_bytes().to_vec())
    });
    let start = Start::With {
        user: Some(user),
        copy: None,
    };
    plan_in(&started(view, start))
}

fn numbers_of_the_rows(list: &Tree) -> &[usize] {
    let scroll = list.node(Tree::ROOT).unwrap().children[1];
    &list.node(scroll).unwrap().children
}

fn children_of(tree: &Tree, number: usize) -> Vec<Node> {
    let node = tree.node(number).unwrap();
    let children = node.children.iter();
    children
        .map(|child| tree.node(*child).unwrap().clone())
        .collect()
}

fn text_of(node: &Node) -> TextOfANode {
    if let NodeKind::Text(text) = &node.kind {
        text.clone()
    } else {
        panic!("{node:?} is no text");
    }
}

struct Row {
    whole: Node,
    mark: Node,
    name: TextOfANode,
    second_line: TextOfANode,
}

impl Row {
    fn shape_of_the_mark(&self) -> String {
        if let NodeKind::TurningSign { .. } = self.mark.kind {
            TURNING.to_owned()
        } else {
            text_of(&self.mark).text
        }
    }

    fn texts(&self) -> [&str; 2] {
        [&self.name.text, &self.second_line.text]
    }
}

fn numbers_of_the_mark_and_of_the_lines(list: &Tree, row: usize) -> [usize; 2] {
    let children = &list.node(row).unwrap().children;
    children.as_slice().try_into().unwrap()
}

fn rows_in(view: View) -> Vec<Row> {
    rows_of(&plan_of(view))
}

fn rows_of(plan: &Plan) -> Vec<Row> {
    let list = plan.tree(PartName::AgentList).unwrap();
    numbers_of_the_rows(list)
        .iter()
        .map(|number| {
            let [mark, lines] = numbers_of_the_mark_and_of_the_lines(list, *number);
            let children = children_of(list, lines);
            let [name, second_line] = <[Node; 2]>::try_from(children).unwrap();
            Row {
                whole: list.node(*number).unwrap().clone(),
                mark: list.node(mark).unwrap().clone(),
                name: text_of(&name),
                second_line: text_of(&second_line),
            }
        })
        .collect()
}

fn row_of(held: ViewedTab, condition: Condition) -> Row {
    let view = view_of(vec![ViewedTab { condition, ..held }]);
    rows_in(view).pop().unwrap()
}

fn row_that_reported(condition: Condition, report: Report) -> Row {
    row_of(that_reported(tab((11, "로그인")), report), condition)
}

fn row_with_a_place_text_that_reported(condition: Condition, report: Report) -> Row {
    let held = that_works_in(tab((12, "결제")), "payment");
    row_of(that_reported(held, report), condition)
}

fn order(command: &str, arguments: Vec<Data>) -> Order {
    Order {
        command: command.to_owned(),
        arguments,
    }
}

fn background_of(plan: &Plan, name: PlaceName) -> Color {
    let mut nodes = plan.trees.window.nodes().iter();
    let place = nodes.find(|node| node.place() == Some(name)).unwrap();
    place.style.background.unwrap()
}

fn areas_of_the_rows_the_names_and_the_second_lines(plan: &Plan) -> Vec<Area> {
    let layout = plan.layout(&Scrolls::default());
    let part = PartName::AgentList;
    let tree = plan.tree(part).unwrap();
    let area_of = |number: usize| {
        let place = NodePlace { part, number };
        let mut placed = layout.placed.iter();
        placed.find(|placed| placed.node == place).unwrap().area
    };
    numbers_of_the_rows(tree)
        .iter()
        .flat_map(|row| {
            let [_, lines] = numbers_of_the_mark_and_of_the_lines(tree, *row);
            let texts = &tree.node(lines).unwrap().children;
            [*row, texts[0], texts[1]]
        })
        .map(area_of)
        .collect()
}

fn names_in_bold(plan: &Plan, part: PartName) -> Vec<String> {
    let nodes = plan.tree(part).unwrap().nodes().iter();
    nodes
        .filter(|node| matches!(node.kind, NodeKind::Text(_)))
        .map(text_of)
        .filter(|text| text.is_bold)
        .map(|text| text.text)
        .collect()
}

fn layers_of_the_default() -> Layers {
    let language = offers::language().unwrap();
    let claude = ClaudeCommands::reporting_through("/hanji-holder report");
    let shipped = Shipped::with_the_default(claude.clone());
    let loading = ReadFiles::of_the_default(&language, &shipped)
        .loading
        .unwrap();
    let mut layer = Box::new(LoadingLayer::of(loading, claude.clone()));
    let mut said = Vec::new();
    loop {
        match layer.advance(STEPS_AT_A_TIME, &mut said) {
            LoadingStep::GoesOn(further) => layer = further,
            LoadingStep::Loaded(loaded) => return Layers::of((*loaded, None), claude).unwrap(),
            LoadingStep::Failed(failure) => panic!("{failure}"),
        }
    }
}

fn spent_on(part: PartName, view: &View) -> (Spent, Tree) {
    let mut layers = layers_of_the_default();
    let function = layers.part(part, LayerName::Default).unwrap().function;
    let arguments = match part {
        PartName::Window | PartName::TabBar | PartName::AgentList => vec![view.data()],
        PartName::FindBar => vec![view.data(), Search::default().data()],
        PartName::Settings => vec![view.data(), Settings::default().data(&layers)],
        PartName::FirstStart => {
            let folders = ["~/shop", "~/work/blog", "/usr/share", "~/"].map(str::to_owned);
            vec![view.data(), list_of(&folders)]
        }
        PartName::CommandPalette => {
            let palettes = awkward_palettes(&layers).into_iter();
            let with_64_commands = palettes.max_by_key(|held| held.palette.commands.len());
            vec![view.data(), with_64_commands.unwrap().palette.data()]
        }
    };
    let mut evaluation = Evaluation::of(function, Purpose::Building, arguments);
    let mut sheet = Sheet::for_the_part(part);
    loop {
        let turn = layers.advance((LayerName::Default, &mut evaluation), STEPS_AT_A_TIME);
        match turn.unwrap() {
            Turn::Paused => {}
            Turn::Asked(call) => {
                let reply = match call.name.as_str() {
                    "key-of" => Reply::Value(Data::Text("⌃⌥⇧⌘Space".to_owned())),
                    "value" => Reply::Value(Data::Boolean(false)),
                    _ => sheet.make(&call, |_| Ok(())).unwrap(),
                };
                evaluation.reply(reply);
            }
            Turn::Ended(result) => {
                let Data::Object(object) = result.unwrap() else {
                    panic!("the part {part:?} gives no node");
                };
                return (evaluation.spent(), sheet.tree_from(object).unwrap());
            }
        }
    }
}

fn view_of_64_long_tabs() -> View {
    let name = "가".repeat(80);
    let place_text = "나".repeat(80);
    let message = "a".repeat(KIBIBYTE);
    let tabs = (1..=64).zip(REPORTS.into_iter().cycle());
    let tabs = tabs.map(|(number, report)| {
        let held = that_works_in(tab((number, &name)), &place_text);
        let held = that_reported(held, report);
        let status = held.status.map(|status| StatusOfATab {
            message: Some(message.clone()),
            ..status
        });
        ViewedTab { status, ..held }
    });
    view_of(tabs.collect())
}

#[test]
fn the_window_has_the_list_at_the_left_of_the_terminals_and_no_tab_bar() {
    let mut view = view_that_shows(12);
    for held in &mut view.tabs {
        held.tab.drawer_is_open = true;
    }

    let plan = plan_of(view);

    let layout = plan.layout(&Scrolls::default());
    let [bar, list, agent, drawer, sample] =
        PlaceName::ALL.map(|name| plan.place_of(&layout, name));
    assert_eq!([bar, sample], [None; 2]);
    let [list, agent, drawer] = [list, agent, drawer].map(Option::unwrap);
    assert_eq!((list.x, list.y, list.height), (0.0, 0.0, 800.0));
    assert_eq!((agent.x, agent.y), (list.width, 0.0));
    assert_eq!((drawer.x, drawer.width), (agent.x, agent.width));
    assert_eq!(drawer.y, agent.y + agent.height);
    assert_eq!(drawer.y + drawer.height, 800.0);
}

#[test]
fn the_lines_stay_over_and_under_the_rows_at_both_ends_of_a_long_list() {
    let plan = plan_of(view_of_64_long_tabs());
    let list = plan.tree(PartName::AgentList).unwrap();
    let children = &list.node(Tree::ROOT).unwrap().children;
    let [head, _, foot] = children.as_slice().try_into().unwrap();
    let of_the_list = |number| NodePlace {
        part: PartName::AgentList,
        number,
    };
    let rows = numbers_of_the_rows(list);
    let mut scrolls = Scrolls::default();
    for (down, seen_whole) in [(-100_000.0, rows[0]), (100_000.0, rows[63])] {
        let in_the_list = Point { x: 100.0, y: 100.0 };
        scrolls.turn(&plan.layout(&scrolls), (in_the_list, down));

        let layout = plan.layout(&scrolls);

        let placed = |number| {
            let mut all = layout.placed.iter();
            all.find(|held| held.node == of_the_list(number)).unwrap()
        };
        let [head, foot] = [head, foot].map(|number: usize| placed(number).area);
        assert_eq!(head.y, 0.0);
        assert_eq!(foot.y + foot.height, 800.0);
        assert_eq!(placed(seen_whole).seen, Some(placed(seen_whole).area));
        for row in rows {
            let seen = placed(*row).seen;
            assert!(seen.is_none_or(|seen| {
                head.y + head.height <= seen.y && seen.y + seen.height <= foot.y
            }));
        }
    }
}

#[test]
fn the_drawer_is_described_as_two_fifths_of_the_height() {
    let plan = plan_of(view_that_shows(12));

    let mut nodes = plan.trees.window.nodes().iter();
    let drawer = nodes
        .find(|node| node.place() == Some(PlaceName::Drawer))
        .unwrap();
    assert_eq!(drawer.style.height, Some(Length::Percent(40.0)));
}

#[test]
fn the_list_has_one_row_a_tab_with_its_name_in_the_order_of_the_tabs() {
    let rows = rows_in(view_that_shows(12)).into_iter();

    let names: Vec<(Option<TabNumber>, String)> =
        rows.map(|row| (row.name.name_of, row.name.text)).collect();
    let wanted = NAMES.map(|(number, name)| (Some(TabNumber(number)), name.to_owned()));
    assert_eq!(names, wanted);
}

#[test]
fn the_row_of_the_shown_tab_alone_is_marked() {
    for (place, (number, name)) in NAMES.into_iter().enumerate() {
        let plan = plan_of(view_that_shows(number));
        assert_eq!(names_in_bold(&plan, PartName::AgentList), [name]);

        let rows = rows_in(view_that_shows(number)).into_iter();
        let grounds: Vec<Option<Color>> = rows.map(|row| row.whole.style.background).collect();
        let marked = grounds[place];
        let count = grounds.iter().filter(|ground| **ground == marked).count();
        assert_eq!(count, 1, "{name}");
    }
}

#[test]
fn the_tab_bar_marks_the_shown_tab_alone() {
    for (number, name) in NAMES {
        let plan = plan_with_the_tab_bar(view_that_shows(number));

        assert_eq!(names_in_bold(&plan, PartName::TabBar), [name]);
    }
}

#[test]
fn a_row_tells_the_state_of_its_tab_by_a_mark_and_in_its_label() {
    for ((condition, report), mark, read_as) in [
        ((Condition::Running, IDLE), "○", "쉬는 중"),
        ((Condition::Running, WORKING), TURNING, "작업 중"),
        ((Condition::Running, DONE), "✓", "완료"),
        ((Condition::Running, SEEN_DONE), "○", "쉬는 중"),
        ((Condition::Running, ERROR), "✕", "오류"),
        ((Condition::Running, SEEN_ERROR), "✕", "오류"),
        ((Condition::Running, BLOCKED), "◆", "확인 필요"),
        ((Condition::Running, NEEDS_PERMISSION), "◆", "허락 필요"),
        ((Condition::Running, NEEDS_AN_ANSWER), "◆", "답변 필요"),
        ((Condition::Running, NEEDS_A_SIGN_IN), "◆", "로그인 필요"),
        ((Condition::Off, NO_STATUS), "□", "꺼짐"),
        ((Condition::Ended, NO_STATUS), "■", "끝남"),
        ((Condition::Ended, IDLE), "■", "끝남"),
        ((Condition::Ended, WORKING), "■", "끝남"),
        ((Condition::Ended, NEEDS_PERMISSION), "■", "끝남"),
        ((Condition::Ended, SEEN_DONE), "■", "끝남"),
        ((Condition::Ended, SEEN_ERROR), "■", "끝남"),
        ((Condition::Ended, DONE), "✓", "완료"),
        ((Condition::Ended, ERROR), "✕", "오류"),
    ] {
        let row = row_that_reported(condition, report);

        let told = format!("{condition:?} {report:?}");
        assert_eq!(row.shape_of_the_mark(), mark, "{told}");
        assert_eq!(row.mark.label.as_deref(), Some(read_as), "{told}");
        let label = format!("로그인, {read_as}");
        assert_eq!(row.whole.label, Some(label), "{told}");
    }
}

#[test]
fn a_row_that_asks_says_what_for_before_its_place_text_in_the_color_of_its_mark() {
    for (condition, report, words) in [
        (Condition::Running, NEEDS_PERMISSION, "허락 필요"),
        (Condition::Running, NEEDS_AN_ANSWER, "답변 필요"),
        (Condition::Running, NEEDS_A_SIGN_IN, "로그인 필요"),
        (Condition::Running, BLOCKED, "확인 필요"),
        (Condition::Running, ERROR, "오류"),
        (Condition::Running, DONE, "완료"),
        (Condition::Ended, ERROR, "오류"),
        (Condition::Ended, DONE, "완료"),
    ] {
        let row = row_with_a_place_text_that_reported(condition, report);

        let told = format!("{condition:?} {report:?}");
        assert_eq!(row.texts(), ["결제", &format!("{words} · payment")]);
        assert_eq!(row.second_line.color, text_of(&row.mark).color, "{told}");
    }
}

#[test]
fn a_row_that_asks_shows_the_words_alone_for_a_tab_without_a_place_text() {
    let row = row_that_reported(Condition::Running, NEEDS_PERMISSION);

    assert_eq!(row.texts(), ["로그인", "허락 필요"]);
    assert_eq!(row.second_line.color, text_of(&row.mark).color);
}

#[test]
fn a_row_that_does_not_ask_shows_its_place_text_alone_in_one_color() {
    let rows = [
        (Condition::Running, WORKING),
        (Condition::Running, IDLE),
        (Condition::Running, SEEN_DONE),
        (Condition::Running, NO_STATUS),
        (Condition::Off, NO_STATUS),
        (Condition::Ended, NO_STATUS),
        (Condition::Ended, NEEDS_PERMISSION),
        (Condition::Ended, SEEN_DONE),
        (Condition::Ended, SEEN_ERROR),
    ]
    .map(|(condition, report)| row_with_a_place_text_that_reported(condition, report));

    for row in &rows {
        assert_eq!(row.texts(), ["결제", "payment"], "{:?}", row.whole.label);
        assert_eq!(row.second_line.color, rows[0].second_line.color);
    }
}

#[test]
fn the_row_of_a_running_tab_without_a_status_shows_and_reads_its_name_alone() {
    let row = row_that_reported(Condition::Running, NO_STATUS);

    assert_eq!(row.shape_of_the_mark(), "");
    assert_eq!(row.mark.label.as_deref(), Some(""));
    assert_eq!(row.texts(), ["로그인", ""]);
    assert_eq!(row.whole.label.as_deref(), Some("로그인"));
}

#[test]
fn no_two_of_the_seven_marks_have_one_shape() {
    let marks = [
        (Condition::Running, BLOCKED),
        (Condition::Running, ERROR),
        (Condition::Running, DONE),
        (Condition::Running, WORKING),
        (Condition::Running, IDLE),
        (Condition::Off, NO_STATUS),
        (Condition::Ended, NO_STATUS),
    ]
    .map(|(condition, report)| row_that_reported(condition, report).shape_of_the_mark());

    let shapes: BTreeSet<&String> = marks.iter().collect();
    assert_eq!(shapes.len(), 7, "{marks:?}");
}

#[test]
fn a_row_shows_its_place_text_under_its_name_and_reads_it_before_the_state() {
    for (report, second_line, label) in [
        (NO_STATUS, "fix-login", "로그인 고치기, fix-login"),
        (WORKING, "fix-login", "로그인 고치기, fix-login, 작업 중"),
        (
            NEEDS_PERMISSION,
            "허락 필요 · fix-login",
            "로그인 고치기, fix-login, 허락 필요",
        ),
        (ERROR, "오류 · fix-login", "로그인 고치기, fix-login, 오류"),
    ] {
        let held = that_works_in(tab((11, "로그인 고치기")), "fix-login");
        let view = view_of(vec![that_reported(held, report)]);

        let row = rows_in(view).pop().unwrap();

        assert_eq!(row.texts(), ["로그인 고치기", second_line]);
        assert_eq!(row.whole.label.as_deref(), Some(label));
    }
}

#[test]
fn the_list_is_read_as_a_list_with_the_shown_tab_selected() {
    let plan = plan_of(view_that_shows(12));
    let layout = plan.layout(&Scrolls::default());

    let read = plan.read_aloud(&layout, (16, Some(TabNumber(12))));

    let entries: Vec<(String, bool)> = read
        .into_iter()
        .filter_map(|read| {
            if let ElementKind::EntryOfAList { is_selected } = read.element.kind {
                Some((read.element.label, is_selected))
            } else {
                None
            }
        })
        .collect();
    let wanted = [
        (NEW_TAB, false),
        ("다른 폴더에서 새 탭 열기", false),
        ("로그인", false),
        ("결제", true),
        ("정산", false),
        ("설정", false),
    ];
    assert_eq!(entries, wanted.map(|(name, is)| (name.to_owned(), is)));
}

fn line_to_check(tabs: Vec<ViewedTab>) -> (Option<String>, Vec<String>) {
    let plan = plan_of(view_of(tabs));
    let list = plan.tree(PartName::AgentList).unwrap();
    let foot = list.node(Tree::ROOT).unwrap().children[2];
    let line = list.node(foot).unwrap().children[0];
    let texts = children_of(list, line).into_iter();
    let texts = texts.map(|node| text_of(&node).text).collect();
    (list.node(line).unwrap().label.clone(), texts)
}

#[test]
fn the_line_to_check_counts_each_other_tab_that_is_done_had_an_error_or_waits() {
    let reports = [IDLE, WORKING, DONE, ERROR, BLOCKED];
    let tabs = (11..).zip(reports);
    let tabs = tabs.map(|(number, report)| that_reported(tab((number, "로그인")), report));

    let (label, texts) = line_to_check(tabs.collect());

    let words = "확인할 탭 3개";
    let key = if cfg!(windows) {
        "Ctrl+Alt+Shift+U"
    } else {
        "⇧⌘U"
    };
    assert_eq!(label.as_deref(), Some(words));
    assert_eq!(texts, ["→", words, key]);
}

#[test]
fn the_line_to_check_leaves_out_the_shown_tab_that_asks_too() {
    let reports = [BLOCKED, WORKING, BLOCKED];
    let tabs = NAMES.into_iter().zip(reports);
    let tabs = tabs.map(|(name, report)| that_reported(tab(name), report));

    let (label, _) = line_to_check(tabs.collect());

    assert_eq!(label.as_deref(), Some("확인할 탭 1개"));
}

#[test]
fn neither_a_status_nor_a_text_moves_a_box_of_the_list() {
    let areas_with = |(name, place_text): (&str, &str), report: Report| {
        let first = that_works_in(tab((11, name)), place_text);
        let first = that_reported(first, report);
        let plan = plan_of(view_of(vec![first, tab((12, "결제"))]));
        areas_of_the_rows_the_names_and_the_second_lines(&plan)
    };
    let before = areas_with(("로그인", ""), NO_STATUS);

    for report in REPORTS {
        for place_text in ["", "fix-login"] {
            let after = areas_with(("로그인", place_text), report);
            assert_eq!(after, before, "{report:?} {place_text}");
        }
    }
    for letters in [0, 10, 80] {
        let long = "가".repeat(letters);
        assert_eq!(areas_with((&long, ""), NO_STATUS), before, "{letters}");
        let after = areas_with(("로그인", &long), NO_STATUS);
        assert_eq!(after, before, "{letters}");
    }
}

#[test]
fn a_row_without_a_place_text_is_as_high_and_has_its_name_as_high_as_one_that_has_it() {
    let with_one = that_works_in(tab((11, "로그인")), "fix-login");
    let plan = plan_of(view_of(vec![with_one, tab((12, "결제"))]));

    let areas = areas_of_the_rows_the_names_and_the_second_lines(&plan);

    let [first, first_name, _, second, second_name, _] = areas[..] else {
        panic!("{areas:?}");
    };
    assert_eq!(rows_of(&plan)[1].texts(), ["결제", ""]);
    assert_eq!(first.height, second.height);
    assert_eq!(first_name.y - first.y, second_name.y - second.y);
}

fn boxes_but_the_mark_of_the_first_row(plan: &Plan) -> Vec<(PartName, Area)> {
    let list = plan.tree(PartName::AgentList).unwrap();
    let first_row = numbers_of_the_rows(list)[0];
    let mark = NodePlace {
        part: PartName::AgentList,
        number: list.node(first_row).unwrap().children[0],
    };
    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    placed
        .filter(|placed| placed.node != mark)
        .map(|placed| (placed.node.part, placed.area))
        .collect()
}

#[test]
fn neither_a_status_nor_a_longer_text_moves_a_box_of_the_window() {
    let boxes_with = |(name, place_text): (&str, &str), report: Report| {
        let first = that_works_in(tab((11, name)), place_text);
        let first = that_reported(first, report);
        let view = view_of(vec![first, tab((12, "결제")), tab((13, "정산"))]);
        let plan = plan_with_the_tab_bar(view);
        boxes_but_the_mark_of_the_first_row(&plan)
    };
    let before = boxes_with(("로그인", ""), WORKING);

    for part in [PartName::Window, PartName::TabBar, PartName::AgentList] {
        assert!(before.iter().any(|(held, _)| *held == part), "{part:?}");
    }
    assert_eq!(boxes_with(("로그인", ""), BLOCKED), before);
    let with_a_longer_name = ("로그인 화면을 고치는 일", "");
    assert_eq!(boxes_with(with_a_longer_name, WORKING), before);
    assert_eq!(boxes_with(("로그인", "fix-login"), WORKING), before);
}

#[test]
fn a_click_on_a_row_shows_its_tab_and_a_double_click_renames_it() {
    let row = row_that_reported(Condition::Running, IDLE).whole;

    let number = || vec![Data::Integer(11)];
    assert_eq!(row.on_click, Some(order("select-tab", number())));
    assert_eq!(row.on_double_click, Some(order("rename-tab", number())));
}

#[test]
fn the_tab_bar_has_a_button_for_each_tab_and_one_for_a_new_tab() {
    let mut view = view_that_shows(12);
    for (held, folder) in view.tabs.iter_mut().zip(["~/a", "~/b", "~/a"]) {
        folder.clone_into(&mut held.tab.folder);
    }
    let plan = plan_with_the_tab_bar(view);

    let bar = plan.tree(PartName::TabBar).unwrap();
    let buttons = &bar.node(Tree::ROOT).unwrap().children;
    let texts_and_orders: Vec<(String, Order)> = buttons
        .iter()
        .map(|button| {
            let text = text_of(&children_of(bar, *button)[0]).text;
            (text, bar.node(*button).unwrap().on_click.clone().unwrap())
        })
        .collect();
    let mut wanted: Vec<(String, Order)> = NAMES
        .into_iter()
        .zip([11, 12, 13])
        .map(|((_, name), id)| {
            let shows_it = order("select-tab", vec![Data::Integer(id)]);
            (name.to_owned(), shows_it)
        })
        .collect();
    wanted.push((NEW_TAB.to_owned(), order("new-tab", Vec::new())));
    assert_eq!(texts_and_orders, wanted);
}

#[test]
fn the_list_has_an_opaque_colour_for_each_appearance() {
    let grounds = [Appearance::Light, Appearance::Dark].map(|appearance| {
        let plan = plan_of(View {
            appearance,
            ..view_that_shows(12)
        });
        background_of(&plan, PlaceName::AgentList)
    });

    assert_ne!(grounds[0], grounds[1]);
    assert_eq!(grounds.map(|ground| ground.alpha), [u8::MAX; 2]);
}

#[test]
fn a_window_example_of_the_user_shows_the_default_list_with_its_tabs() {
    let language = offers::language().unwrap();
    let claude = ClaudeCommands::reporting_through("/hanji-holder report");
    let shipped = Shipped::with_the_default(claude);
    let user = ReadFiles::read(&language, |_| {
        Content::Bytes(WINDOW_WITH_THREE_TABS.as_bytes().to_vec())
    });
    let said = &mut Vec::new();
    let mut layers = layers_of(Some(user), (&language, &shipped), said).unwrap();
    let example = layers.examples().pop().unwrap();
    assert_eq!(example.name, "창");
    let built = layers.build_the_example((&example.name, example.appearance), said);

    let plan = built.unwrap().unwrap().plan(LINES);

    let rows = rows_of(&plan);
    let texts: Vec<[&str; 2]> = rows.iter().map(Row::texts).collect();
    let wanted = [["로그인", "fix-login"], ["결제", "허락 필요"], ["정산", ""]];
    assert_eq!(texts, wanted);
    let marks: Vec<String> = rows.iter().map(Row::shape_of_the_mark).collect();
    assert_eq!(marks, ["", "◆", ""]);
    assert_eq!(names_in_bold(&plan, PartName::AgentList), ["로그인"]);
    assert_eq!((plan.size.width, plan.size.height), (1_200.0, 800.0));
    let light = background_of(&plan_of(view_that_shows(11)), PlaceName::AgentList);
    assert_eq!(background_of(&plan, PlaceName::AgentList), light);
}

#[test]
fn each_part_takes_at_most_half_of_each_limit_with_64_tabs() {
    let view = view_of_64_long_tabs();

    for part in PartName::ALL {
        let (spent, tree) = spent_on(part, &view);

        assert!(spent.steps <= 50_000, "{part:?} {spent:?}");
        assert!(spent.bytes <= 2 * KIBIBYTE * KIBIBYTE, "{part:?} {spent:?}");
        assert!(spent.deepest <= 5_000, "{part:?} {spent:?}");
        assert!(tree.nodes().len() <= 5_000, "{part:?}");
    }
}
