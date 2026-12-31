#![cfg(test)]

use hanji_catalog::default_configuration::DefaultConfiguration;
use hanji_configuration::examples::KindOfExample;
use hanji_configuration::layout::Scrolls;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Length, PlaceName};

use crate::components::document::{Document, SHOWN, TURNING, printed};
use crate::components::drawn::{assert_near, drawn_in, plan_in};
use crate::world::{default_configuration, shipped, shipped_with};

const STATES_OF_A_ROW: [&str; 11] = [
    "상태 없음",
    "작업 중",
    "쉬는 중",
    "기다림",
    "오류",
    "완료",
    "꺼짐",
    "끝남",
    "보이는 탭",
    "일하는 곳 없음",
    "긴 이름",
];
const STATES_OF_A_MARK: [&str; 8] = [
    "없음",
    "기다림",
    "오류",
    "완료",
    "쉬는 중",
    "작업 중",
    "꺼짐",
    "끝남",
];
const STATES_OF_A_ROW_OF_A_SETTING: [&str; 6] = [
    "여럿 중 하나",
    "고르는 창",
    "올리고 내림",
    "파일이 정한 값",
    "macOS가 막은 알림",
    "긴 값",
];
const LONG_FOLDER: &str =
    "~/work/reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-us";
const WIDTH_OF_THE_LONG_FOLDER: f32 = 487.44;
const BUTTONS_AND_THEIR_BOLD_WIDTHS: [(&str, f32); 3] =
    [("새 탭", 23.86), ("고르기", 31.14), ("닫기", 20.76)];
const SEVERAL_TABS: [&str; 18] = [
    TURNING,
    "로그인",
    "fix-login",
    SHOWN,
    "◆",
    "결제",
    "payment",
    "✓",
    "정산",
    "settle",
    "○",
    "배포",
    "deploy",
    "■",
    "문서",
    "write-docs",
    "새 탭",
    "폴더…",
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
        named("목록의 줄", &STATES_OF_A_ROW, (224.0, 46.0)),
        named("상태의 표시", &STATES_OF_A_MARK, (30.0, 30.0)),
        named("단추", &["새 탭", "고르기", "닫기"], (60.0, 40.0)),
        named("에이전트 목록", &["탭 여럿", "탭 없음"], (240.0, 480.0)),
        named("에이전트 목록", &["넘치는 목록"], (240.0, 320.0)),
        named("탭 줄", &["탭 셋"], (480.0, 36.0)),
        named(
            "찾기 줄",
            &["빈 칸", "맞은 곳", "없음", "너무 많음"],
            (480.0, 36.0),
        ),
        named("고르는 칸", &["고른 것", "고르지 않은 것"], (60.0, 40.0)),
        named("설정의 줄", &STATES_OF_A_ROW_OF_A_SETTING, (464.0, 46.0)),
        named(
            "설정 화면",
            &["고를 수 있음", "파일이 정한 값", "기본 설정을 쓰는 중"],
            (960.0, 800.0),
        ),
        named("설정 화면", &["좁은 화면"], (240.0, 320.0)),
        named("창", &["탭 여럿", "탭 없음", "서랍 열림"], (1_200.0, 800.0)),
        named("창", &["좁은 창"], (480.0, 320.0)),
    ]
    .concat()
}

#[test]
fn the_list_of_hanji_draw_holds_the_46_examples_in_their_order() {
    let list = printed(&shipped(), &["--list"]);

    let wanted = wanted_examples().into_iter();
    let wanted: Vec<String> = wanted.map(|(name, _, _)| name).collect();
    assert_eq!(wanted.len(), 46);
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

fn sizes_of(entry: &str, shipped: &Shipped) -> Vec<(f32, f32)> {
    let configuration = DefaultConfiguration::of(shipped).unwrap();
    let declared = configuration.layers.examples().into_iter();
    let of_the_entry = declared.filter(|example| example.name.starts_with(&format!("{entry}/")));
    of_the_entry
        .map(|example| (example.size.width, example.size.height))
        .collect()
}

fn sizes_of_the_rows_in_the_window(shipped: &Shipped) -> Vec<(f32, f32)> {
    let drawn = drawn_in(&plan_in(shipped, "창/탭 여럿", Appearance::Light)).into_iter();
    drawn
        .filter(|drawn| drawn.node.on_double_click.is_some())
        .map(|row| (row.area.width, row.area.height))
        .collect()
}

#[test]
fn a_higher_row_of_the_window_is_as_high_in_the_examples_of_the_rows() {
    let shipped = shipped_with(("tokens.scm", ":size-row 46"), ":size-row 90");

    assert_eq!(
        sizes_of_the_rows_in_the_window(&shipped),
        [(224.0, 90.0); 5]
    );
    assert_eq!(sizes_of("목록의 줄", &shipped), [(224.0, 90.0); 11]);
    assert_eq!(sizes_of("설정의 줄", &shipped), [(464.0, 90.0); 6]);
}

#[test]
fn a_wider_list_of_the_window_is_as_wide_in_its_examples_and_leaves_those_of_a_row() {
    let shipped = shipped_with(("tokens.scm", ":size-list 240"), ":size-list 300");

    assert_eq!(
        sizes_of_the_rows_in_the_window(&shipped),
        [(284.0, 46.0); 5]
    );
    assert_eq!(
        sizes_of("에이전트 목록", &shipped),
        [(300.0, 480.0), (300.0, 480.0), (300.0, 320.0)]
    );
    assert_eq!(sizes_of("목록의 줄", &shipped), [(224.0, 46.0); 11]);
}

fn rows_and_texts_under_their_names(name: &str) -> (usize, Vec<String>) {
    let drawn = drawn_in(&plan_in(&shipped(), name, Appearance::Light));
    let rows = drawn.iter();
    let rows = rows.filter(|drawn| drawn.node.on_double_click.is_some());
    let names_with_the_next = drawn
        .windows(2)
        .filter(|both| both[0].node.name_of().is_some());
    let under_the_names = names_with_the_next.map(|both| {
        assert!(both[1].area.y >= both[0].area.y + both[0].area.height);
        both[1].text().text
    });
    let texts = under_the_names.filter(|text| !text.is_empty()).collect();
    (rows.count(), texts)
}

#[test]
fn each_row_of_the_other_examples_has_a_place_text_under_its_name() {
    for (name, wanted) in [
        ("목록의 줄/보이는 탭", 1),
        ("에이전트 목록/탭 여럿", 5),
        ("에이전트 목록/넘치는 목록", 64),
        ("창/좁은 창", 5),
    ] {
        let (count_of_rows, place_texts) = rows_and_texts_under_their_names(name);

        assert_eq!(
            (count_of_rows, place_texts.len()),
            (wanted, wanted),
            "{name}"
        );
        let told = Document::of(name).tells();
        assert!(told.contains(&place_texts[0]), "{name}: {told:?}");
    }
}

#[test]
fn each_state_of_a_row_shows_its_mark_its_name_and_its_place_text_on_the_panel() {
    for (state, mark) in [
        ("상태 없음", None),
        ("작업 중", Some(TURNING)),
        ("쉬는 중", Some("○")),
        ("기다림", Some("◆")),
        ("오류", Some("✕")),
        ("완료", Some("✓")),
        ("꺼짐", Some("□")),
        ("끝남", Some("■")),
    ] {
        let document = Document::of(&format!("목록의 줄/{state}"));

        let wanted: Vec<&str> = [mark, Some("로그인"), Some("fix-login")]
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(document.tells(), wanted, "{state}");
        assert_eq!(document.grounds_at_rest(), ["#f3f3f5"], "{state}");
    }
}

#[test]
fn the_row_of_the_shown_tab_shows_a_bold_name_and_no_mark() {
    let document = Document::of("목록의 줄/보이는 탭");

    assert_eq!(document.tells(), [SHOWN, "로그인", "fix-login"]);
    let mut elements = document.elements.iter();
    let name = elements.find(|element| element.text == "로그인").unwrap();
    assert_eq!(name.styled("font-weight"), "700");
}

#[test]
fn the_row_with_long_texts_ends_each_of_them_with_an_ellipsis() {
    let document = Document::of("목록의 줄/긴 이름");

    let told = document.tells();
    let [mark, name, place_text] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert_eq!(mark, "◆");
    for text in [name, place_text] {
        assert_eq!(text.chars().count(), 80);
        assert!(document.ends_with_an_ellipsis(text), "{text}");
    }
}

#[test]
fn a_row_with_a_place_text_and_one_without_show_the_name_at_one_place() {
    let [with_one, without_one] = ["상태 없음", "일하는 곳 없음"].map(|state| {
        let name = format!("목록의 줄/{state}");
        let drawn = drawn_in(&plan_in(&shipped(), &name, Appearance::Light));
        let mut names = drawn.into_iter();
        let name_of_the_tab = names.find(|drawn| drawn.node.name_of().is_some());
        (Document::of(&name).tells(), name_of_the_tab.unwrap().area)
    });

    assert_eq!(with_one.0, ["로그인", "fix-login"]);
    assert_eq!(without_one.0, ["로그인"]);
    assert_eq!(with_one.1, without_one.1);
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
        Some("□"),
        Some("■"),
    ];
    for (state, sign) in STATES_OF_A_MARK.into_iter().zip(signs) {
        let document = Document::of(&format!("상태의 표시/{state}"));

        let wanted: Vec<&str> = sign.into_iter().collect();
        assert_eq!(document.tells(), wanted, "{state}");
    }
}

#[test]
fn the_examples_of_the_list_show_the_rows_that_fit_above_the_buttons() {
    assert_eq!(Document::of("에이전트 목록/탭 여럿").tells(), SEVERAL_TABS);
    assert_eq!(
        Document::of("에이전트 목록/탭 없음").tells(),
        ["새 탭", "폴더…"]
    );

    let name = "에이전트 목록/넘치는 목록";
    let rows = drawn_in(&plan_in(&shipped(), name, Appearance::Light));
    let rows = rows.iter();
    let rows = rows.filter(|drawn| drawn.node.on_double_click.is_some());
    assert_eq!(rows.count(), 64);
    let those_that_fit = (1..=6).flat_map(|place| [format!("탭 {place}"), "fix-login".to_owned()]);
    let wanted: Vec<String> = [SHOWN.to_owned()]
        .into_iter()
        .chain(those_that_fit)
        .chain(["새 탭", "폴더…"].map(str::to_owned))
        .collect();
    assert_eq!(Document::of(name).tells(), wanted);
}

#[test]
fn the_example_of_the_tab_bar_shows_three_tabs_and_the_button() {
    let document = Document::of("탭 줄/탭 셋");

    assert_eq!(document.tells(), ["로그인", SHOWN, "결제", "정산", "새 탭"]);
}

#[test]
fn the_examples_of_the_find_bar_show_the_word_and_its_count() {
    let words_of = |state: &str| Document::of(&format!("찾기 줄/{state}")).tells();

    assert_eq!(words_of("빈 칸"), Vec::<String>::new());
    assert_eq!(words_of("맞은 곳"), ["error", "2/3"]);
    assert_eq!(words_of("없음"), ["zzz", "없음"]);
    assert_eq!(words_of("너무 많음"), ["e", "1/10000+"]);
}

#[test]
fn the_examples_of_the_button_show_their_words_whole() {
    for (words, points) in BUTTONS_AND_THEIR_BOLD_WIDTHS {
        let document = Document::of(&format!("단추/{words}"));

        assert_eq!(document.tells(), [words]);
        assert!(document.width_of(words) >= points, "{words}");
    }
}

#[test]
fn the_examples_of_the_choice_show_the_chosen_value_in_bold() {
    for (state, words, weight) in [("고른 것", "켬", "700"), ("고르지 않은 것", "끔", "400")]
    {
        let document = Document::of(&format!("고르는 칸/{state}"));

        let mut elements = document.elements.iter();
        let shown = elements.find(|element| !element.text.is_empty()).unwrap();
        assert_eq!(shown.text, words);
        assert_eq!(shown.styled("font-weight"), weight, "{state}");
    }
}

#[test]
fn the_choice_of_an_example_stands_alone_in_a_frame_that_is_seen_whole() {
    for state in ["고른 것", "고르지 않은 것"] {
        let plan = plan_in(&shipped(), &format!("고르는 칸/{state}"), Appearance::Light);

        let placed = plan.layout(&Scrolls::default()).placed.into_iter();
        let mut frames = placed.filter(|placed| {
            let node = plan.node(placed.node).unwrap();
            node.style.borders.around.is_some()
        });
        let frame = frames.next().unwrap();
        assert_eq!((frame.area.width, frame.area.height), (48.0, 28.0));
        assert_eq!(frame.seen, Some(frame.area), "{state}");
        assert_eq!(plan.node(frame.node).unwrap().children.len(), 1);
        assert_eq!(frames.next(), None, "{state}");
    }
}

fn words_in(name: &str) -> Vec<String> {
    let told = Document::of(name).tells().into_iter();
    told.filter(|words| words != SHOWN).collect()
}

#[test]
fn the_examples_of_the_row_of_a_setting_show_a_name_and_what_can_be_done() {
    let wanted: [&[&str]; 6] = [
        &["알림", "켬", "끔"],
        &["새 탭의 폴더", "~/", "고르기"],
        &["글자 크기", "14", "작게", "크게"],
        &["글자 크기", "init.scm에서 정한 값이에요: 15"],
        &[
            "알림",
            "시스템 설정의 알림에서 hanji를 켜 주세요",
            "켬",
            "끔",
        ],
        &["새 탭의 폴더", LONG_FOLDER, "고르기"],
    ];
    for (state, wanted) in STATES_OF_A_ROW_OF_A_SETTING.into_iter().zip(wanted) {
        assert_eq!(words_in(&format!("설정의 줄/{state}")), wanted, "{state}");
    }
    assert_eq!(LONG_FOLDER.chars().count(), 80);
    let document = Document::of("설정의 줄/긴 값");
    assert!(document.cuts_with_an_ellipsis((LONG_FOLDER, WIDTH_OF_THE_LONG_FOLDER)));
}

fn rows_and_commands_in(state: &str) -> Vec<usize> {
    let name = format!("설정 화면/{state}");
    let drawn = drawn_in(&plan_in(&shipped(), &name, Appearance::Light));
    let height_of_a_row = Some(Length::Points(46.0));
    let of_each = drawn.chunk_by(|_, next| next.node.style.height != height_of_a_row);
    let counts = of_each.skip(1).map(|row| {
        let targets = row.iter().filter(|drawn| drawn.node.on_click.is_some());
        targets.count()
    });
    counts.collect()
}

#[test]
fn the_examples_of_the_settings_show_what_each_row_offers() {
    for (state, wanted) in [
        ("고를 수 있음", [1, 2, 2, 2, 1, 2, 3, 3, 2, 2, 2, 2, 1, 1]),
        ("파일이 정한 값", [1, 2, 2, 2, 0, 0, 3, 3, 2, 2, 2, 2, 1, 1]),
        (
            "기본 설정을 쓰는 중",
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1],
        ),
    ] {
        assert_eq!(rows_and_commands_in(state), wanted, "{state}");
    }
    let set_by_a_file = words_in("설정 화면/파일이 정한 값").into_iter();
    let naming_the_file = set_by_a_file.filter(|words| words.starts_with("init.scm에서"));
    assert_eq!(
        naming_the_file.collect::<Vec<_>>(),
        [
            "init.scm에서 정한 값이에요: Menlo",
            "init.scm에서 정한 값이에요: 14",
        ]
    );
}

#[test]
fn the_narrow_settings_show_the_head_and_the_rows_that_fit_under_it() {
    let shown = words_in("설정 화면/좁은 화면");

    assert_eq!(shown[..2], ["설정", "닫기"]);
    let names = ["새 탭의 폴더", "글꼴", "글자 크기"];
    let are_shown = names.map(|name| shown.iter().any(|words| words == name));
    assert_eq!(are_shown, [true, true, false]);
}

#[test]
fn the_examples_of_the_window_show_their_tabs_and_regions() {
    assert_eq!(Document::of("창/탭 여럿").tells(), SEVERAL_TABS);
    assert_eq!(Document::of("창/탭 없음").tells(), ["새 탭", "폴더…"]);
    assert_eq!(
        Document::of("창/서랍 열림").tells(),
        [SHOWN, "로그인", "fix-login", "결제", "새 탭", "폴더…"]
    );
    let narrow = Document::of("창/좁은 창");
    assert_eq!(narrow.tells(), SEVERAL_TABS);
    assert!(narrow.has_the_size((480, 320)), "{}", narrow.whole);
}

#[test]
fn the_narrow_window_shows_each_of_its_five_rows_whole() {
    let plan = plan_in(&shipped(), "창/좁은 창", Appearance::Light);

    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    let rows = placed.filter(|placed| {
        let node = plan.node(placed.node).unwrap();
        node.on_double_click.is_some()
    });
    let are_whole: Vec<bool> = rows
        .map(|row| row.seen.is_some_and(|seen| seen == row.area))
        .collect();

    assert_eq!(are_whole, [true; 5]);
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
fn an_example_without_a_background_of_its_own_stands_on_that_of_what_holds_it() {
    let panel = "#232326";
    let raised_surface = "#2a2a2e";
    for (name, (width, height), background) in [
        ("상태의 표시/오류", (30, 30), panel),
        ("단추/새 탭", (60, 40), panel),
        ("에이전트 목록/탭 없음", (240, 480), panel),
        ("탭 줄/탭 셋", (480, 36), panel),
        ("고르는 칸/고른 것", (60, 40), raised_surface),
        ("설정의 줄/여럿 중 하나", (464, 46), raised_surface),
    ] {
        let document = Document::drawn_with(&shipped(), &["--appearance", "dark", name]);

        let grounds = document.elements.iter();
        let mut grounds = grounds.filter(|element| element.is("ground"));
        let ground = grounds.next().unwrap();
        assert_eq!(ground.styled("background"), background, "{name}");
        assert_eq!(ground.styled("width"), format!("{width}px"), "{name}");
        assert_eq!(ground.styled("height"), format!("{height}px"), "{name}");
        assert!(document.has_the_size((width, height)), "{name}");
    }
}
