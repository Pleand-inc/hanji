#![cfg(test)]

use hanji_app::configuration::examples::KindOfExample;
use hanji_app::configuration::tree::PlaceName;
use hanji_app::pipe::told::Appearance;

use crate::components::document::{Document, SHOWN, TURNING, printed};
use crate::components::drawn::{assert_near, drawn_in, plan_in};
use crate::world::{default_configuration, shipped};

const STATES_OF_A_ROW: [&str; 13] = [
    "상태 없음",
    "작업 중",
    "쉬는 중",
    "허락 필요",
    "답변 필요",
    "로그인 필요",
    "확인 필요",
    "오류",
    "완료",
    "꺼짐",
    "끝남",
    "보이는 탭",
    "긴 이름",
];
const STATES_OF_A_MARK: [&str; 6] = ["없음", "기다림", "오류", "완료", "쉬는 중", "작업 중"];
const SEVERAL_TABS: [&str; 14] = [
    TURNING,
    "로그인",
    SHOWN,
    "◆",
    "결제",
    "허락 필요",
    "✓",
    "정산",
    "완료",
    "○",
    "배포",
    "문서",
    "끝남",
    "새 탭",
];

type ListedExample = (String, KindOfExample, (f32, f32));

fn named(entry: &str, states: &[&str], size: (f32, f32)) -> Vec<ListedExample> {
    let kind = if entry == "창" {
        KindOfExample::Window
    } else {
        KindOfExample::Node
    };
    let states = states.iter();
    states
        .map(|state| (format!("{entry}/{state}"), kind, size))
        .collect()
}

fn wanted_examples() -> Vec<ListedExample> {
    [
        named("목록의 줄", &STATES_OF_A_ROW, (224.0, 30.0)),
        named("상태의 표시", &STATES_OF_A_MARK, (30.0, 30.0)),
        named("단추", &["새 탭"], (60.0, 40.0)),
        named("에이전트 목록", &["탭 여럿", "탭 없음"], (240.0, 480.0)),
        named("에이전트 목록", &["넘치는 목록"], (240.0, 320.0)),
        named("탭 줄", &["탭 셋"], (480.0, 32.0)),
        named("창", &["탭 여럿", "탭 없음", "서랍 열림"], (1_200.0, 800.0)),
        named("창", &["좁은 창"], (480.0, 320.0)),
    ]
    .concat()
}

#[test]
fn the_list_of_hanji_draw_holds_the_28_examples_in_their_order() {
    let list = printed(&shipped(), &["--list"]);

    let wanted = wanted_examples().into_iter();
    let wanted: Vec<String> = wanted.map(|(name, _, _)| name).collect();
    assert_eq!(wanted.len(), 28);
    assert_eq!(list.lines().collect::<Vec<_>>(), wanted);
}

#[test]
fn each_example_is_declared_with_the_form_and_the_size_of_its_entry() {
    let declared = default_configuration().layers.examples().into_iter();

    let declared: Vec<ListedExample> = declared
        .map(|example| {
            let size = (example.size.width, example.size.height);
            (example.name, example.kind, size)
        })
        .collect();
    assert_eq!(declared, wanted_examples());
}

#[test]
fn each_state_of_a_row_shows_its_mark_and_its_words_on_the_panel() {
    for (state, mark, words) in [
        ("상태 없음", None, None),
        ("작업 중", Some(TURNING), None),
        ("쉬는 중", Some("○"), None),
        ("허락 필요", Some("◆"), Some("허락 필요")),
        ("답변 필요", Some("◆"), Some("답변 필요")),
        ("로그인 필요", Some("◆"), Some("로그인 필요")),
        ("확인 필요", Some("◆"), Some("확인 필요")),
        ("오류", Some("✕"), Some("오류")),
        ("완료", Some("✓"), Some("완료")),
        ("꺼짐", None, Some("꺼짐")),
        ("끝남", None, Some("끝남")),
    ] {
        let document = Document::of(&format!("목록의 줄/{state}"));

        let wanted: Vec<&str> = [mark, Some("로그인"), words]
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(document.tells(), wanted, "{state}");
        assert_eq!(document.grounds_at_rest(), ["#f3f3f5"], "{state}");
    }
}

#[test]
fn the_row_of_the_shown_tab_shows_a_bold_name_alone() {
    let document = Document::of("목록의 줄/보이는 탭");

    assert_eq!(document.tells(), [SHOWN, "로그인"]);
    let mut elements = document.elements.iter();
    let name = elements.find(|element| element.text == "로그인").unwrap();
    assert_eq!(name.styled("font-weight"), "700");
}

#[test]
fn the_row_with_a_long_name_ends_the_name_with_an_ellipsis() {
    let document = Document::of("목록의 줄/긴 이름");

    let told = document.tells();
    let [mark, name, words] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert_eq!([mark, words], ["◆", "허락 필요"]);
    assert_eq!(name.chars().count(), 80);
    assert!(document.ends_with_an_ellipsis(name));
}

#[test]
fn each_example_of_a_mark_shows_its_sign() {
    let signs = [
        None,
        Some("◆"),
        Some("✕"),
        Some("✓"),
        Some("○"),
        Some(TURNING),
    ];
    for (state, sign) in STATES_OF_A_MARK.into_iter().zip(signs) {
        let document = Document::of(&format!("상태의 표시/{state}"));

        let wanted: Vec<&str> = sign.into_iter().collect();
        assert_eq!(document.tells(), wanted, "{state}");
    }
}

#[test]
fn the_examples_of_the_list_show_the_rows_that_fit_above_the_button() {
    assert_eq!(Document::of("에이전트 목록/탭 여럿").tells(), SEVERAL_TABS);
    assert_eq!(Document::of("에이전트 목록/탭 없음").tells(), ["새 탭"]);

    let name = "에이전트 목록/넘치는 목록";
    let rows = drawn_in(&plan_in(&shipped(), name, Appearance::Light));
    let rows = rows.iter().filter(|drawn| drawn.node.label.is_some());
    let rows = rows.filter(|drawn| drawn.node.on_click.is_some());
    assert_eq!(rows.count(), 64);
    let those_that_fit = (1..=9).map(|place| format!("탭 {place}"));
    let wanted: Vec<String> = [SHOWN.to_owned()]
        .into_iter()
        .chain(those_that_fit)
        .chain(["새 탭".to_owned()])
        .collect();
    assert_eq!(Document::of(name).tells(), wanted);
}

#[test]
fn the_example_of_the_tab_bar_shows_three_tabs_and_the_button() {
    let document = Document::of("탭 줄/탭 셋");

    assert_eq!(document.tells(), ["로그인", SHOWN, "결제", "정산", "새 탭"]);
}

#[test]
fn the_examples_of_the_window_show_their_tabs_and_regions() {
    assert_eq!(Document::of("창/탭 여럿").tells(), SEVERAL_TABS);
    assert_eq!(Document::of("창/탭 없음").tells(), ["새 탭"]);
    assert_eq!(
        Document::of("창/서랍 열림").tells(),
        [SHOWN, "로그인", "결제", "새 탭"]
    );
    let narrow = Document::of("창/좁은 창");
    assert_eq!(narrow.tells(), SEVERAL_TABS);
    assert!(narrow.has_the_size((480, 320)), "{}", narrow.whole);
}

#[test]
fn the_region_of_an_open_drawer_stands_below_that_of_the_agent_terminal() {
    let plan = plan_in(&shipped(), "창/서랍 열림", Appearance::Light);
    let regions = drawn_in(&plan).into_iter();
    let regions = regions.filter(|drawn| {
        let place = drawn.node.place();
        place == Some(PlaceName::AgentTerminal) || place == Some(PlaceName::Drawer)
    });

    let regions: Vec<_> = regions.collect();

    let [agent, drawer] = regions.as_slice() else {
        panic!("{regions:?}");
    };
    assert_eq!(drawer.node.place(), Some(PlaceName::Drawer));
    assert_near(drawer.area.y, agent.area.y + agent.area.height);
    let terminals = Document::of("창/서랍 열림");
    let terminals = terminals.grounds_at_rest().into_iter();
    assert_eq!(terminals.filter(|ground| *ground == "#ffffff").count(), 2);
}

#[test]
fn an_example_without_a_background_of_its_own_stands_on_the_panel() {
    for (name, (width, height)) in [
        ("상태의 표시/오류", (30, 30)),
        ("단추/새 탭", (60, 40)),
        ("에이전트 목록/탭 없음", (240, 480)),
        ("탭 줄/탭 셋", (480, 32)),
    ] {
        let document = Document::drawn_with(&shipped(), &["--appearance", "dark", name]);

        let grounds = document.elements.iter();
        let mut grounds = grounds.filter(|element| element.is("ground"));
        let ground = grounds.next().unwrap();
        assert_eq!(ground.styled("background"), "#232326", "{name}");
        assert_eq!(ground.styled("width"), format!("{width}px"), "{name}");
        assert_eq!(ground.styled("height"), format!("{height}px"), "{name}");
        assert!(document.has_the_size((width, height)), "{name}");
    }
}
