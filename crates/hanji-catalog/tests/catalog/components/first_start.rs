#![cfg(test)]

use hanji_configuration::layout::{Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::NodeKind;

use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, assert_near, color, drawn_in, plan_in, shipped_with_the_node,
    with_the_node,
};
use crate::world::shipped_with;

const LARGE: (u16, u16) = (960, 800);
const SMALL: (u16, u16) = (480, 320);
const TWO_FOLDERS: &str = "(list \"~/shop\" \"~/\")";
const FOUR_FOLDERS: &str = "(list \"~/shop\" \"~/work/blog\" \"/usr/share\" \"~/\")";
const SENTENCE: &str = "한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.";
const FAR_DOWN: f32 = 100_000.0;

fn node_of(folders: &str) -> String {
    format!("(first-start-of (view-of '() #f appearance) {folders})")
}

struct FirstStart {
    plan: Plan,
    drawn: Vec<Drawn>,
}

impl FirstStart {
    fn of_the_plan(plan: Plan) -> Self {
        let drawn = drawn_in(&plan);
        Self { plan, drawn }
    }

    fn built(folders: &str, place: (u16, u16), appearance: Appearance) -> Self {
        let shipped = shipped_with_the_node(&node_of(folders), place);
        Self::of_the_plan(plan_in(&shipped, NAME_OF_THE_EXAMPLE, appearance))
    }

    fn of(shipped: Shipped, folders: &str) -> Self {
        let shipped = with_the_node(shipped, &node_of(folders), LARGE);
        Self::of_the_plan(plan_in(&shipped, NAME_OF_THE_EXAMPLE, Appearance::Light))
    }

    fn texts(&self) -> Vec<&Drawn> {
        let texts = self.drawn.iter();
        texts
            .filter(
                |drawn| matches!(&drawn.node.kind, NodeKind::Text(text) if !text.text.is_empty()),
            )
            .collect()
    }

    fn told(&self) -> Vec<String> {
        self.texts().iter().map(|drawn| drawn.text().text).collect()
    }

    fn text(&self, words: &str) -> &Drawn {
        let texts = self.texts().into_iter();
        let mut texts = texts.filter(|drawn| drawn.text().text == words);
        texts.next().unwrap()
    }

    fn targets(&self) -> Vec<Area> {
        let targets = self.drawn.iter();
        let targets = targets.filter(|drawn| drawn.node.on_click.is_some());
        targets.map(|drawn| drawn.area).collect()
    }

    fn labels(&self) -> Vec<&str> {
        let labels = self.drawn.iter();
        labels
            .filter_map(|drawn| drawn.node.label.as_deref())
            .collect()
    }

    fn column(&self) -> Area {
        let first = self.text("Claude를 어느 폴더에서").area;
        let last = *self.targets().last().unwrap();
        Area {
            x: last.x,
            y: first.y,
            width: last.width,
            height: last.y + last.height - first.y,
        }
    }

    fn placed_button(&self, scrolls: &Scrolls) -> Placed {
        let placed = self.plan.layout(scrolls).placed.into_iter();
        let mut buttons = placed.filter(|placed| {
            let node = self.plan.node(placed.node).unwrap();
            node.label.as_deref() == Some("시작")
        });
        buttons.next().unwrap()
    }
}

#[test]
fn the_first_start_stands_in_the_middle_of_a_large_window() {
    let start = FirstStart::built(TWO_FOLDERS, LARGE, Appearance::Light);

    let column = start.column();
    assert_eq!((column.x, column.width), (260.0, 440.0));
    assert_near(column.y, 800.0 - column.y - column.height);
    let ground = start.drawn[0].node.style.background;
    assert_eq!(ground, Some(color(0xff_ffff)));
    assert_eq!(
        start.told(),
        [
            "Claude를 어느 폴더에서",
            "시작할까요?",
            SENTENCE,
            "shop",
            "~/shop",
            "✓",
            "홈 폴더",
            "~/",
            "다른 폴더 고르기…",
            "시작",
        ]
    );
    let heights = start.texts();
    let heights = heights.iter().map(|drawn| drawn.area.y);
    let rows: Vec<f32> = [0, 1, 2, 3, 6, 8, 9]
        .into_iter()
        .filter_map(|place| heights.clone().nth(place))
        .collect();
    assert!(rows.is_sorted(), "{rows:?}");
}

#[test]
fn the_title_the_sentence_the_folders_and_the_button_stand_at_their_distances() {
    let start = FirstStart::built(TWO_FOLDERS, LARGE, Appearance::Light);

    let title = ["Claude를 어느 폴더에서", "시작할까요?"].map(|words| start.text(words));
    for line in title {
        let text = line.text();
        assert_eq!((text.size, text.is_bold), (24.0, true));
        assert_eq!(text.color, Some(color(0x1d_1d1f)));
        assert_near(line.area.x, 260.0);
    }
    let sentence = start.text(SENTENCE);
    assert_near(
        sentence.area.y,
        title[1].area.y + title[1].area.height + 8.0,
    );
    assert_near(sentence.area.x, 260.0);
    assert_near(sentence.text().size, 14.0);
    assert_eq!(sentence.text().color, Some(color(0x55_555c)));
    let mut edge = sentence.area.y + sentence.area.height;
    for (target, room) in start.targets().iter().zip([24.0, 2.0, 2.0, 24.0]) {
        assert_near(target.y, edge + room);
        edge = target.y + target.height;
    }
    for words in ["shop", "홈 폴더", "다른 폴더 고르기…"] {
        assert_near(start.text(words).area.x, 276.0);
    }
}

#[test]
fn four_folders_stand_in_their_order_in_the_dark_appearance() {
    let start = FirstStart::built(FOUR_FOLDERS, LARGE, Appearance::Dark);

    assert_eq!(
        start.labels(),
        [
            "shop, ~/shop, 고름",
            "blog, ~/work/blog",
            "share, /usr/share",
            "홈 폴더, ~/",
            "다른 폴더 고르기…",
            "시작",
        ]
    );
    let ground = start.drawn[0].node.style.background;
    assert_eq!(ground, Some(color(0x18_181a)));
    for (words, written) in [("시작할까요?", 0xe6_e6e8), (SENTENCE, 0xad_adb5)] {
        assert_eq!(start.text(words).text().color, Some(color(written)));
    }
}

#[test]
fn the_first_start_scrolls_to_its_button_in_a_small_window() {
    let start = FirstStart::built(FOUR_FOLDERS, SMALL, Appearance::Light);
    let mut scrolls = Scrolls::default();

    let column = start.column();
    assert_eq!((column.x, column.y, column.width), (24.0, 24.0, 432.0));
    let on_the_folders = Point { x: 240.0, y: 200.0 };
    let layout = start.plan.layout(&scrolls);
    assert!(scrolls.turn(&layout, (on_the_folders, FAR_DOWN)));

    let button = start.placed_button(&scrolls);
    assert_eq!(button.seen, Some(button.area));
    assert_near(button.area.y + button.area.height, 320.0 - 24.0);
}

#[test]
fn a_folder_that_was_pressed_is_the_chosen_one_and_no_row_moves() {
    let before = FirstStart::built(TWO_FOLDERS, LARGE, Appearance::Light);
    let with_the_home_chosen = shipped_with(
        ("folders.scm", "(define-value 'chosen-start-folder #f)"),
        "(define-value 'chosen-start-folder \"~/\")",
    );

    let after = FirstStart::of(with_the_home_chosen, TWO_FOLDERS);

    assert_eq!(after.labels()[..2], ["shop, ~/shop", "홈 폴더, ~/, 고름"]);
    assert_eq!(after.targets(), before.targets());
}
