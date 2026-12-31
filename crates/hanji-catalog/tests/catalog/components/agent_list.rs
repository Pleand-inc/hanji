#![cfg(test)]

use hanji_configuration::layout::{Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;

use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, drawn_in, order, plan_in, shipped_with_the_node,
};

const TWO_TABS: &str = "(list plain-tab (tab-at-place (put plain-tab :name \"결제\") 2))";
const PAST_THE_LAST_ROW: f32 = 100_000.0;

struct List {
    plan: Plan,
    region: Drawn,
    rows: Vec<Drawn>,
    button: Drawn,
    second_button: Drawn,
}

fn list_of(tabs: &str, height: u16) -> List {
    let node = format!("(agent-list-of (view-of {tabs} 1 appearance))");
    let shipped = shipped_with_the_node(&node, (240, height));
    let plan = plan_in(&shipped, NAME_OF_THE_EXAMPLE, Appearance::Light);
    let drawn = drawn_in(&plan);
    let regions = drawn.iter();
    let mut regions = regions.filter(|drawn| drawn.node.kind == NodeKind::Scroll);
    let region = regions.next().unwrap().clone();
    let targets = drawn.into_iter();
    let mut targets: Vec<Drawn> = targets
        .filter(|drawn| drawn.node.on_click.is_some())
        .collect();
    let second_button = targets.pop().unwrap();
    let button = targets.pop().unwrap();
    List {
        plan,
        region,
        rows: targets,
        button,
        second_button,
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

#[test]
fn a_list_with_two_tabs_has_two_rows_above_its_button() {
    let list = list_of(TWO_TABS, 800);

    assert_eq!(
        areas_of(&list.rows),
        [
            area((8.0, 8.0), (224.0, 46.0)),
            area((8.0, 56.0), (224.0, 46.0)),
        ]
    );
    let labels = list.rows.iter().map(|row| row.node.label.as_deref());
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [Some("로그인, fix-login"), Some("결제, fix-login")]
    );
    assert_eq!(list.button.area, area((8.0, 764.0), (56.0, 28.0)));
    assert_eq!(list.button.node.on_click, Some(order("new-tab", None)));
    let from_the_lowest = drawn_in(&list.plan).into_iter().rev();
    let words: Vec<String> = from_the_lowest
        .filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)))
        .map(|drawn| drawn.text().text)
        .take(2)
        .collect();
    assert_eq!(words, ["폴더…", "새 탭"]);
}

#[test]
fn the_second_button_stands_beside_the_first_and_opens_the_folders() {
    let list = list_of(TWO_TABS, 800);

    let button = list.second_button;
    assert_eq!(button.area, area((72.0, 764.0), (56.0, 28.0)));
    assert_eq!(button.node.label.as_deref(), Some("폴더…"));
    assert_eq!(button.node.on_click, Some(order("open-folders", None)));
}

#[test]
fn a_list_with_more_rows_than_fit_cuts_them_above_its_button() {
    let list = list_of("most-tabs", 320);

    assert_eq!(list.rows.len(), 64);
    assert_eq!(list.region.area, area((0.0, 0.0), (240.0, 276.0)));
    assert_eq!(list.button.area, area((8.0, 284.0), (56.0, 28.0)));
    let targets = targets_after(&list.plan, &Scrolls::default());
    let heights = targets.iter().map(|placed| {
        let seen = placed.seen.map(|seen| seen.height);
        seen.unwrap_or_default()
    });
    let heights: Vec<f32> = heights.collect();
    let wanted = [vec![46.0; 5], vec![28.0], vec![0.0; 58], vec![28.0; 2]].concat();
    assert_eq!(heights, wanted);
}

#[test]
fn the_rows_scroll_to_the_last_and_the_button_stays() {
    let list = list_of("most-tabs", 320);
    let mut scrolls = Scrolls::default();
    let on_the_rows = Point { x: 100.0, y: 100.0 };

    let layout = list.plan.layout(&scrolls);
    assert!(scrolls.turn(&layout, (on_the_rows, PAST_THE_LAST_ROW)));

    let targets = targets_after(&list.plan, &scrolls);
    let last_row = targets[63];
    assert_eq!(last_row.seen, Some(last_row.area));
    assert!(last_row.area.y + last_row.area.height <= 276.0);
    assert_eq!(targets[64].area, list.button.area);
}

#[test]
fn a_list_without_a_tab_holds_its_two_buttons_and_no_row() {
    let list = list_of("'()", 800);

    assert_eq!(list.rows, []);
    let clicks = [list.button, list.second_button].map(|button| button.node.on_click);
    assert_eq!(
        clicks,
        ["new-tab", "open-folders"].map(|command| Some(order(command, None)))
    );
}
