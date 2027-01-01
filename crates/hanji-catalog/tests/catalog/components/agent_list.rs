#![cfg(test)]

use hanji_configuration::layout::{Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::{Node, NodeKind};

use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, color, drawn_in, order, plan_in, shipped_with_the_node,
};

const TWO_TABS: &str = "(list plain-tab (tab-at-place (put plain-tab :name \"결제\") 2))";
const WITH_A_TAB_TO_CHECK: &str = "(view-of
  (list plain-tab (tab-at-place (put (tab-with-status :blocked) :name \"결제\") 2))
  1
  appearance)";
const MOST_TABS_WITH_THE_60TH_BLOCKED: &str = "(map (lambda (tab)
       (if (= (get tab :id) 60) (put tab :status :blocked) tab))
     most-tabs)";
const PAST_THE_LAST_ROW: f32 = 100_000.0;

struct List {
    plan: Plan,
    region: Drawn,
    rows: Vec<Drawn>,
    line_of_a_new_tab: Drawn,
    small_button: Drawn,
    line_to_check: Option<Drawn>,
    line_of_the_settings: Drawn,
}

fn view_with(tabs: &str) -> String {
    format!("(view-of {tabs} 1 appearance)")
}

fn list_of(view: &str, height: u16) -> List {
    let node = format!("(agent-list-of {view})");
    let shipped = shipped_with_the_node(&node, (240, height));
    let plan = plan_in(&shipped, NAME_OF_THE_EXAMPLE, Appearance::Light);
    let drawn = drawn_in(&plan);
    let regions = drawn.iter();
    let mut regions = regions.filter(|drawn| drawn.node.kind == NodeKind::Scroll);
    let region = regions.next().unwrap().clone();
    let targets = drawn.into_iter();
    let targets = targets.filter(|drawn| drawn.node.on_click.is_some());
    let (rows, others): (Vec<Drawn>, Vec<Drawn>) =
        targets.partition(|drawn| drawn.node.on_double_click.is_some());
    let (to_check, others): (Vec<Drawn>, Vec<Drawn>) = others
        .into_iter()
        .partition(|drawn| drawn.node.on_click == Some(order("select-tab-to-check", None)));
    assert!(to_check.len() <= 1, "{to_check:?}");
    let [line_of_a_new_tab, small_button, line_of_the_settings] = others.try_into().unwrap();
    List {
        plan,
        region,
        rows,
        line_of_a_new_tab,
        small_button,
        line_to_check: to_check.into_iter().next(),
        line_of_the_settings,
    }
}

fn areas_of(rows: &[Drawn]) -> Vec<Area> {
    rows.iter().map(|row| row.area).collect()
}

fn targets_after(plan: &Plan, scrolls: &Scrolls) -> Vec<Placed> {
    let placed = plan.layout(scrolls).placed.into_iter();
    placed
        .filter(|placed| plan.node(placed.node).unwrap().on_click.is_some())
        .collect()
}

fn first_two_texts_in(plan: &Plan, line: &Drawn) -> Vec<String> {
    let drawn = drawn_in(plan).into_iter();
    let after_the_line = drawn.skip_while(|drawn| drawn != line).skip(1);
    after_the_line
        .take(2)
        .map(|drawn| drawn.text().text)
        .collect()
}

fn is_bold_in(plan: &Plan, words: &str) -> bool {
    let drawn = drawn_in(plan).into_iter();
    let mut texts = drawn.filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)));
    let named = texts.find(|drawn| drawn.text().text == words);
    named.unwrap().text().is_bold
}

#[test]
fn a_list_with_two_tabs_has_two_rows_between_its_lines() {
    let list = list_of(&view_with(TWO_TABS), 800);

    assert_eq!(
        areas_of(&list.rows),
        [
            area((8.0, 56.0), (224.0, 46.0)),
            area((8.0, 104.0), (224.0, 46.0)),
        ]
    );
    let labels = list.rows.iter().map(|row| row.node.label.as_deref());
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [Some("로그인, fix-login"), Some("결제, fix-login")]
    );
    for (line, wanted, (texts, command)) in [
        (
            &list.line_of_a_new_tab,
            area((8.0, 8.0), (192.0, 32.0)),
            (["+", "새 탭"], "new-tab"),
        ),
        (
            &list.line_of_the_settings,
            area((8.0, 760.0), (224.0, 32.0)),
            (["⚙︎", "설정"], "open-settings"),
        ),
    ] {
        assert_eq!(line.area, wanted, "{command}");
        assert_eq!(first_two_texts_in(&list.plan, line), texts);
        assert_eq!(line.node.on_click, Some(order(command, None)));
    }
}

#[test]
fn the_small_button_stands_beside_the_first_line_and_opens_the_folders() {
    let list = list_of(&view_with(TWO_TABS), 800);

    let button = list.small_button;
    assert_eq!(button.area, area((204.0, 8.0), (28.0, 32.0)));
    let label = button.node.label.as_deref();
    assert_eq!(label, Some("다른 폴더에서 새 탭 열기"));
    assert_eq!(button.node.on_click, Some(order("open-folders", None)));
}

#[test]
fn a_list_with_more_rows_than_fit_cuts_them_between_its_lines() {
    let list = list_of(&view_with("most-tabs"), 320);

    assert_eq!(list.rows.len(), 64);
    assert_eq!(list.region.area, area((0.0, 48.0), (240.0, 190.0)));
    let under_the_rows = list.line_of_the_settings.area;
    assert_eq!(under_the_rows, area((8.0, 280.0), (224.0, 32.0)));
    let targets = targets_after(&list.plan, &Scrolls::default());
    let heights = targets.iter().map(|placed| {
        let seen = placed.seen.map(|seen| seen.height);
        seen.unwrap_or_default()
    });
    let heights: Vec<f32> = heights.collect();
    let wanted = [
        vec![32.0; 2],
        vec![46.0; 3],
        vec![38.0],
        vec![0.0; 60],
        vec![32.0],
    ];
    assert_eq!(heights, wanted.concat());
}

#[test]
fn the_rows_scroll_to_the_last_and_the_lines_stay() {
    let list = list_of(&view_with("most-tabs"), 320);
    let mut scrolls = Scrolls::default();
    let on_the_rows = Point { x: 100.0, y: 100.0 };

    let layout = list.plan.layout(&scrolls);
    assert!(scrolls.turn(&layout, (on_the_rows, PAST_THE_LAST_ROW)));

    let targets = targets_after(&list.plan, &scrolls);
    let [line_of_a_new_tab, _, rows @ .., line_of_the_settings] = targets.as_slice() else {
        panic!("{targets:?}");
    };
    let last_row = rows.last().unwrap();
    assert_eq!(last_row.seen, Some(last_row.area));
    assert!(last_row.area.y + last_row.area.height <= 238.0);
    assert_eq!(line_of_a_new_tab.area, list.line_of_a_new_tab.area);
    assert_eq!(line_of_the_settings.area, list.line_of_the_settings.area);
}

#[test]
fn the_line_to_check_stands_over_the_settings_and_is_never_the_marked_one() {
    let with_open_settings = format!("(with-open-settings {WITH_A_TAB_TO_CHECK})");

    for (view, background_of_the_settings) in [
        (WITH_A_TAB_TO_CHECK, color(0xf3_f3f5)),
        (&with_open_settings, color(0xcf_cfd8)),
    ] {
        let list = list_of(view, 800);

        let line = list.line_to_check.unwrap();
        assert_eq!(line.area, area((8.0, 726.0), (224.0, 32.0)));
        let texts = first_two_texts_in(&list.plan, &line);
        assert_eq!(texts, ["→", "확인할 탭 1개"]);
        assert_eq!(line.node.style.background, Some(color(0xf3_f3f5)));
        assert!(!is_bold_in(&list.plan, &texts[1]));
        let of_the_settings = list.line_of_the_settings.node.style.background;
        assert_eq!(of_the_settings, Some(background_of_the_settings));
    }
}

fn places_of(list: &List) -> Vec<Area> {
    let others = [
        &list.region,
        &list.line_of_a_new_tab,
        &list.small_button,
        &list.line_of_the_settings,
    ];
    let others = others.map(|drawn| drawn.area).to_vec();
    [others, areas_of(&list.rows)].concat()
}

#[test]
fn the_place_of_the_line_to_check_is_kept_and_holds_nothing_without_a_tab_to_check() {
    let without = list_of(&view_with("most-tabs"), 320);
    let with = list_of(&view_with(MOST_TABS_WITH_THE_60TH_BLOCKED), 320);

    for list in [&without, &with] {
        assert_eq!(list.region.area, area((0.0, 48.0), (240.0, 190.0)));
    }
    assert_eq!(places_of(&without), places_of(&with));
    assert_eq!(
        with.line_to_check.unwrap().area,
        area((8.0, 246.0), (224.0, 32.0))
    );
    let shown = nodes_seen_between(&without.plan, (238.0, 280.0));
    assert_eq!(shown.len(), 2, "{shown:#?}");
    assert!(shown.iter().all(shows_nothing_and_takes_no_press));
}

fn nodes_seen_between(plan: &Plan, (upper, lower): (f32, f32)) -> Vec<Node> {
    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    let in_the_place = placed.filter(|placed| {
        placed
            .seen
            .is_some_and(|seen| seen.y >= upper && seen.y < lower)
    });
    in_the_place
        .map(|placed| plan.node(placed.node).unwrap().clone())
        .collect()
}

fn shows_nothing_and_takes_no_press(node: &Node) -> bool {
    matches!(node.kind, NodeKind::Row | NodeKind::Column)
        && node.style.background.is_none()
        && node.style.hover_background.is_none()
        && node.label.is_none()
        && [
            &node.on_click,
            &node.on_double_click,
            &node.on_secondary_click,
        ]
        .into_iter()
        .all(Option::is_none)
}

#[test]
fn a_list_without_a_tab_holds_its_lines_and_its_button_and_no_row() {
    let list = list_of(&view_with("'()"), 800);

    assert_eq!(list.rows, []);
    let clicks = [
        list.line_of_a_new_tab,
        list.small_button,
        list.line_of_the_settings,
    ]
    .map(|target| target.node.on_click);
    assert_eq!(
        clicks,
        ["new-tab", "open-folders", "open-settings"].map(|command| Some(order(command, None)))
    );
}

#[test]
fn the_line_of_open_settings_is_marked_and_no_row_is() {
    let view = format!("(with-open-settings (view-of {TWO_TABS} 2 appearance))");
    let list = list_of(&view, 800);

    let marked = list.line_of_the_settings.node.style.background;
    assert_eq!(marked, Some(color(0xcf_cfd8)));
    assert!(is_bold_in(&list.plan, "설정"));
    for (row, name) in list.rows.iter().zip(["로그인", "결제"]) {
        assert_eq!(row.node.style.background, Some(color(0xf3_f3f5)), "{name}");
        assert!(!is_bold_in(&list.plan, name), "{name}");
    }
}
