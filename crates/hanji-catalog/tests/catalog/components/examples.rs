#![cfg(test)]

use hanji_catalog::default_configuration::DefaultConfiguration;
use hanji_configuration::examples::KindOfExample;
use hanji_configuration::layout::{Plan, Scrolls};
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Length, PlaceName};
use hanji_lisp::Data;

use crate::components::document::{
    Document, LONG_FOLDER, SHOWN, TURNING, WIDTH_OF_THE_LONG_FOLDER, printed,
};
use crate::components::drawn::{
    KEY_OF_A_NEW_TAB, KEY_OF_THE_NEXT_TO_CHECK, KEY_OF_THE_SETTINGS, assert_near, color, drawn_in,
    plan_in,
};
use crate::world::{changed, default_configuration, shipped, shipped_with};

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
const STATES_OF_A_ROW_OF_A_SETTING: [&str; 5] = [
    "켜고 끔",
    "여럿 중 하나",
    "올리고 내림",
    "파일이 정한 값",
    "macOS가 막은 알림",
];
const STATES_OF_A_ROW_THAT_OPENS: [&str; 2] = ["시작 폴더", "긴 값"];
const WIDTH_OF_THE_BOLD_WORDS_OF_THE_BUTTON: f32 = 23.86;
const LINES_OVER_THE_ROWS: [&str; 4] = ["+", "새 탭", KEY_OF_A_NEW_TAB, "▾"];
const LINE_TO_CHECK: [&str; 3] = ["→", "확인할 탭 1개", KEY_OF_THE_NEXT_TO_CHECK];
const LINE_UNDER_THE_ROWS: [&str; 3] = ["⚙︎", "설정", KEY_OF_THE_SETTINGS];
const STATES_OF_A_LINE: [&str; 4] = ["새 탭", "설정", "보이는 설정", "키 없음"];
const STATES_OF_A_FOLDER: [&str; 4] = [
    "고른 폴더",
    "고르지 않은 폴더",
    "긴 경로",
    "다른 폴더 고르기",
];
const STATES_OF_A_COMMAND: [&str; 4] = ["키 있음", "키 없음", "고른 명령", "긴 제목"];
const SEVERAL_TABS: [&str; 16] = [
    TURNING,
    "로그인",
    "fix-login",
    SHOWN,
    "◆",
    "결제",
    "허락 필요 · payment",
    "✓",
    "정산",
    "완료 · settle",
    "○",
    "배포",
    "deploy",
    "■",
    "문서",
    "write-docs",
];

type ListedExample = (String, KindOfExample, (f32, f32));

fn between_the_lines(rows: &[&str]) -> Vec<String> {
    let told = [&LINES_OVER_THE_ROWS, rows, &LINE_UNDER_THE_ROWS].concat();
    told.into_iter().map(str::to_owned).collect()
}

fn over_the_line_to_check(rows: &[&str]) -> Vec<String> {
    between_the_lines(&[rows, &LINE_TO_CHECK].concat())
}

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
        named("단추", &["새 탭"], (60.0, 40.0)),
        named("목록의 단추", &STATES_OF_A_LINE, (184.0, 32.0)),
        named("작은 단추", &["다른 폴더", "닫기"], (40.0, 40.0)),
        named("에이전트 목록", &["탭 여럿", "탭 없음"], (240.0, 480.0)),
        named("에이전트 목록", &["넘치는 목록"], (240.0, 320.0)),
        named("에이전트 목록", &["설정이 열림"], (240.0, 480.0)),
        named("탭 줄", &["탭 셋"], (480.0, 36.0)),
        named(
            "찾기 줄",
            &["빈 칸", "맞은 곳", "없음", "너무 많음"],
            (480.0, 36.0),
        ),
        named("고르는 칸", &["고른 것", "고르지 않은 것"], (90.0, 40.0)),
        named("스위치", &["켬", "끔"], (60.0, 40.0)),
        named("크기 조절", &["14"], (120.0, 40.0)),
        named("설정의 줄", &STATES_OF_A_ROW_OF_A_SETTING, (464.0, 52.0)),
        named("여는 줄", &STATES_OF_A_ROW_THAT_OPENS, (464.0, 52.0)),
        named("터미널 견본", &["빈 자리"], (464.0, 104.0)),
        named(
            "설정 화면",
            &["고를 수 있음", "파일이 정한 값", "기본 설정을 쓰는 중"],
            (960.0, 1_152.0),
        ),
        named("설정 화면", &["좁은 화면"], (240.0, 320.0)),
        named("폴더의 줄", &STATES_OF_A_FOLDER, (440.0, 56.0)),
        named("으뜸 단추", &["시작"], (440.0, 40.0)),
        named("처음 화면", &["쓰던 폴더", "홈 폴더만"], (960.0, 800.0)),
        named("처음 화면", &["낮은 창"], (480.0, 320.0)),
        named("명령의 줄", &STATES_OF_A_COMMAND, (552.0, 36.0)),
        named("명령 찾기", &["모든 명령"], (560.0, 344.0)),
        named("명령 찾기", &["찾은 명령"], (560.0, 164.0)),
        named("명령 찾기", &["없음"], (560.0, 92.0)),
        named("명령 찾기", &["식"], (560.0, 48.0)),
        named("명령 찾기", &["식의 값"], (560.0, 100.0)),
        named("명령 찾기", &["식의 오류"], (560.0, 134.0)),
        named("창", &["탭 여럿", "탭 없음", "서랍 열림"], (1_200.0, 800.0)),
        named("창", &["좁은 창"], (480.0, 320.0)),
    ]
    .concat()
}

#[test]
fn the_list_of_hanji_draw_holds_the_74_examples_in_their_order() {
    let list = printed(&shipped(), &["--list"]);

    let wanted = wanted_examples().into_iter();
    let wanted: Vec<String> = wanted.map(|(name, _, _)| name).collect();
    assert_eq!(wanted.len(), 74);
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
}

#[test]
fn higher_rows_of_the_settings_are_as_high_in_their_examples() {
    let shipped = shipped_with(("tokens.scm", ":size-setting 52"), ":size-setting 90");

    assert_eq!(sizes_of("설정의 줄", &shipped), [(464.0, 90.0); 5]);
    assert_eq!(sizes_of("여는 줄", &shipped), [(464.0, 90.0); 2]);
    let settings = plan_in(&shipped, "설정 화면/고를 수 있음", Appearance::Light);
    let rows = drawn_in(&settings).into_iter();
    let rows = rows.filter(|drawn| drawn.node.style.height == Some(Length::Points(90.0)));
    let heights: Vec<f32> = rows.map(|row| row.area.height).collect();
    assert_eq!(heights, [90.0; 14]);
}

#[test]
fn a_higher_sample_is_as_high_in_its_example_and_in_the_settings() {
    let shipped = shipped_with(("tokens.scm", ":size-sample 104"), ":size-sample 150");

    assert_eq!(sizes_of("터미널 견본", &shipped), [(464.0, 150.0)]);
    let settings = plan_in(&shipped, "설정 화면/고를 수 있음", Appearance::Light);
    let heights: Vec<f32> = samples_in(&settings)
        .iter()
        .map(|area| area.height)
        .collect();
    assert_eq!(heights, [150.0]);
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
        [
            (300.0, 480.0),
            (300.0, 480.0),
            (300.0, 320.0),
            (300.0, 480.0)
        ]
    );
    assert_eq!(sizes_of("목록의 줄", &shipped), [(224.0, 46.0); 11]);
}

#[test]
fn a_higher_line_a_higher_folder_and_a_wider_first_start_change_the_sides_of_their_examples() {
    let changes = [
        (":size-line 32", ":size-line 40"),
        (":size-folder 56", ":size-folder 70"),
        (":size-main-button 40", ":size-main-button 50"),
        (":size-start 440", ":size-start 500"),
    ];
    let shipped = changes
        .into_iter()
        .fold(shipped(), |shipped, (before, after)| {
            changed(shipped, ("tokens.scm", before), after)
        });

    assert_eq!(sizes_of("목록의 단추", &shipped), [(184.0, 40.0); 4]);
    assert_eq!(sizes_of("폴더의 줄", &shipped), [(500.0, 70.0); 4]);
    assert_eq!(sizes_of("으뜸 단추", &shipped), [(500.0, 50.0)]);
}

#[test]
fn higher_rows_of_the_commands_and_a_wider_palette_change_the_sides_of_their_examples() {
    let higher = shipped_with(("tokens.scm", ":size-command 36"), ":size-command 50");
    let shipped = changed(
        higher,
        ("tokens.scm", ":size-command-palette 560"),
        ":size-command-palette 700",
    );

    assert_eq!(sizes_of("명령의 줄", &shipped), [(552.0, 50.0); 4]);
    assert_eq!(
        sizes_of("명령 찾기", &shipped),
        [344.0, 164.0, 92.0, 48.0, 100.0, 134.0].map(|height| (700.0, height))
    );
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
fn each_state_of_a_row_shows_its_mark_its_name_and_its_second_line_on_the_panel() {
    for (state, mark, second_line) in [
        ("상태 없음", None, "fix-login"),
        ("작업 중", Some(TURNING), "fix-login"),
        ("쉬는 중", Some("○"), "fix-login"),
        ("기다림", Some("◆"), "허락 필요 · fix-login"),
        ("오류", Some("✕"), "오류 · fix-login"),
        ("완료", Some("✓"), "완료 · fix-login"),
        ("꺼짐", Some("□"), "fix-login"),
        ("끝남", Some("■"), "fix-login"),
    ] {
        let document = Document::of(&format!("목록의 줄/{state}"));

        let wanted: Vec<&str> = [mark, Some("로그인"), Some(second_line)]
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
    let [mark, name, second_line] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert_eq!(mark, "◆");
    let place_text = second_line.strip_prefix("허락 필요 · ").unwrap();
    for text in [name, place_text] {
        assert_eq!(text.chars().count(), 80);
    }
    for line in [name, second_line] {
        assert!(document.ends_with_an_ellipsis(line), "{line}");
    }
}

#[test]
fn the_rows_that_wait_are_read_with_the_permission_that_they_wait_for() {
    for state in ["기다림", "긴 이름"] {
        let name = format!("목록의 줄/{state}");
        let drawn = drawn_in(&plan_in(&shipped(), &name, Appearance::Light));

        let mut labels = drawn.into_iter().filter_map(|drawn| drawn.node.label);
        let label = labels.next().unwrap();
        assert!(label.contains("허락 필요"), "{label}");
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
fn the_examples_of_the_list_show_the_rows_that_fit_between_the_lines() {
    assert_eq!(
        Document::of("에이전트 목록/탭 여럿").tells(),
        over_the_line_to_check(&SEVERAL_TABS)
    );
    assert_eq!(
        Document::of("에이전트 목록/탭 없음").tells(),
        between_the_lines(&[])
    );

    let name = "에이전트 목록/넘치는 목록";
    let rows = drawn_in(&plan_in(&shipped(), name, Appearance::Light));
    let rows = rows.iter();
    let rows = rows.filter(|drawn| drawn.node.on_double_click.is_some());
    assert_eq!(rows.count(), 64);
    let those_that_fit = [
        SHOWN,
        "탭 1",
        "fix-login",
        "탭 2",
        "fix-login",
        "탭 3",
        "fix-login",
        "탭 4",
        "fix-login",
    ];
    assert_eq!(
        Document::of(name).tells(),
        between_the_lines(&those_that_fit)
    );
}

#[test]
fn the_list_with_open_settings_marks_its_last_line_alone_and_holds_the_same_tabs() {
    let told = Document::of("에이전트 목록/설정이 열림").tells();

    let rows = SEVERAL_TABS.into_iter().filter(|words| *words != SHOWN);
    let rows: Vec<&str> = rows.collect();
    let wanted = [
        &LINES_OVER_THE_ROWS,
        rows.as_slice(),
        &LINE_TO_CHECK,
        &[SHOWN],
        &LINE_UNDER_THE_ROWS,
    ]
    .concat();
    assert_eq!(told, wanted);
}

#[test]
fn the_examples_of_the_lines_show_their_sign_their_words_and_their_key() {
    let wanted: [&[&str]; 4] = [
        &["+", "새 탭", KEY_OF_A_NEW_TAB],
        &["⚙︎", "설정", KEY_OF_THE_SETTINGS],
        &[SHOWN, "⚙︎", "설정", KEY_OF_THE_SETTINGS],
        &["+", "새 탭"],
    ];
    for (state, wanted) in STATES_OF_A_LINE.into_iter().zip(wanted) {
        let told = Document::of(&format!("목록의 단추/{state}")).tells();
        assert_eq!(told, wanted, "{state}");
    }
    let open = Document::of("목록의 단추/보이는 설정");
    let mut elements = open.elements.iter();
    let words = elements.find(|element| element.text == "설정").unwrap();
    assert_eq!(words.styled("font-weight"), "700");
    assert_eq!(Document::of("작은 단추/다른 폴더").tells(), ["▾"]);
    assert_eq!(Document::of("작은 단추/닫기").tells(), ["✕"]);
}

#[test]
fn the_examples_of_the_folders_show_the_chosen_one_and_end_a_long_path() {
    let wanted: [&[&str]; 4] = [
        &["shop", "~/shop", "✓"],
        &["shop", "~/shop"],
        &[
            "reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-us",
            LONG_FOLDER,
            "✓",
        ],
        &["다른 폴더 고르기…"],
    ];
    for (state, wanted) in STATES_OF_A_FOLDER.into_iter().zip(wanted) {
        let told = Document::of(&format!("폴더의 줄/{state}")).tells();
        assert_eq!(told, wanted, "{state}");
    }
    let long = Document::of("폴더의 줄/긴 경로");
    assert!(long.cuts_with_an_ellipsis((LONG_FOLDER, WIDTH_OF_THE_LONG_FOLDER)));
    let button = Document::of("으뜸 단추/시작");
    assert_eq!(button.tells(), ["시작"]);
    assert!(button.shows_whole("시작"));
}

fn paths_in_the_first_start(state: &str) -> Vec<String> {
    let plan = plan_in(&shipped(), &format!("처음 화면/{state}"), Appearance::Light);
    let folders = drawn_in(&plan).into_iter();
    let orders = folders.filter_map(|drawn| drawn.node.on_click);
    let chosen = orders.filter(|order| order.command == "choose-start-folder");
    chosen.map(|order| told_path(&order.arguments)).collect()
}

fn told_path(arguments: &[Data]) -> String {
    let [Data::Text(path)] = arguments else {
        panic!("{arguments:?}");
    };
    path.clone()
}

#[test]
fn the_examples_of_the_first_start_show_their_folders_and_the_low_one_its_title() {
    let used_before = ["~/shop", "~/work/blog", "/usr/share", "~/"];
    for (state, wanted) in [
        ("쓰던 폴더", used_before.as_slice()),
        ("홈 폴더만", &["~/"]),
        ("낮은 창", &used_before),
    ] {
        assert_eq!(paths_in_the_first_start(state), wanted, "{state}");
    }
    for state in ["쓰던 폴더", "홈 폴더만"] {
        let told = Document::of(&format!("처음 화면/{state}")).tells();
        for path in paths_in_the_first_start(state) {
            assert!(told.contains(&path), "{state}: {told:?}");
        }
    }
    let low = Document::of("처음 화면/낮은 창").tells();
    assert_eq!(low[..2], ["Claude를 어느 폴더에서", "시작할까요?"]);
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
fn the_examples_of_an_expression_show_it_over_its_value_or_its_error() {
    let words_of = |state: &str| words_in(&format!("명령 찾기/{state}"));

    assert_eq!(words_of("식"), ["(iota 40)"]);
    let value = words_of("식의 값");
    assert_eq!(value.len(), 3, "{value:?}");
    assert_eq!(value[0], "(iota 40)");
    assert!(value[1].starts_with("(0 1 2"), "{value:?}");
    assert!(value[2].ends_with("39)"), "{value:?}");
    let error = words_of("식의 오류");
    assert_eq!(error.len(), 5, "{error:?}");
    assert_eq!(
        error[..2],
        ["(length 3)", "1번째 글자: 값의 종류가 맞지 않아요"]
    );
    assert!(error[4].contains("the integer 3"), "{error:?}");
}

#[test]
fn the_example_of_the_button_shows_its_words_whole() {
    let document = Document::of("단추/새 탭");

    assert_eq!(document.tells(), ["새 탭"]);
    assert!(document.width_of("새 탭") >= WIDTH_OF_THE_BOLD_WORDS_OF_THE_BUTTON);
}

#[test]
fn the_examples_of_the_choice_show_the_chosen_value_in_bold() {
    for (state, words, weight) in [
        ("고른 것", "볼 때 시작", "700"),
        ("고르지 않은 것", "바로 시작", "400"),
    ] {
        let document = Document::of(&format!("고르는 칸/{state}"));

        let mut elements = document.elements.iter();
        let shown = elements.find(|element| !element.text.is_empty()).unwrap();
        assert_eq!(shown.text, words);
        assert_eq!(shown.styled("font-weight"), weight, "{state}");
    }
}

#[test]
fn the_choice_of_an_example_stands_alone_on_a_track_that_is_seen_whole() {
    for state in ["고른 것", "고르지 않은 것"] {
        let plan = plan_in(&shipped(), &format!("고르는 칸/{state}"), Appearance::Light);

        let placed = plan.layout(&Scrolls::default()).placed.into_iter();
        let mut tracks = placed.filter(|placed| {
            let node = plan.node(placed.node).unwrap();
            node.style.background == Some(color(0xe6_e6ea))
        });
        let track = tracks.next().unwrap();
        assert_eq!((track.area.width, track.area.height), (68.0, 28.0));
        assert_eq!(track.seen, Some(track.area), "{state}");
        assert_eq!(plan.node(track.node).unwrap().children.len(), 1);
        assert_eq!(tracks.next(), None, "{state}");
    }
}

#[test]
fn the_examples_of_the_switch_are_read_with_the_side_on_which_their_knob_stands() {
    for (state, from_the_left) in [("켬", 18.0), ("끔", 2.0)] {
        let drawn = drawn_in(&plan_in(
            &shipped(),
            &format!("스위치/{state}"),
            Appearance::Light,
        ));

        let mut parts = drawn.iter();
        let switch = parts.find(|drawn| drawn.node.on_click.is_some()).unwrap();
        let knob = parts.find(|drawn| drawn.node.style.background.is_some());
        let label = switch.node.label.clone();
        assert_eq!(label, Some(format!("알림, {state}")));
        assert_near(knob.unwrap().area.x - switch.area.x, from_the_left);
    }
}

#[test]
fn the_example_of_the_steps_shows_the_size_between_them() {
    let name = "크기 조절/14";
    assert_eq!(Document::of(name).tells(), ["−", "14", "+"]);
    let drawn = drawn_in(&plan_in(&shipped(), name, Appearance::Light));
    let labels = drawn.into_iter().filter_map(|drawn| drawn.node.label);
    assert_eq!(
        labels.collect::<Vec<_>>(),
        ["글자 크기 작게", "글자 크기 크게"]
    );
}

fn words_in(name: &str) -> Vec<String> {
    let told = Document::of(name).tells().into_iter();
    told.filter(|words| words != SHOWN).collect()
}

#[test]
fn the_examples_of_the_row_of_a_setting_show_a_name_and_what_can_be_done() {
    let wanted: [&[&str]; 5] = [
        &["알림"],
        &["꺼진 탭", "hanji를 다시 켰을 때", "볼 때 시작", "바로 시작"],
        &["글자 크기", "−", "14", "+"],
        &["글자 크기", "init.scm에서 정한 값이에요: 15"],
        &["알림", "시스템 설정의 알림에서 hanji를 켜 주세요"],
    ];
    for (state, wanted) in STATES_OF_A_ROW_OF_A_SETTING.into_iter().zip(wanted) {
        assert_eq!(words_in(&format!("설정의 줄/{state}")), wanted, "{state}");
    }
}

#[test]
fn the_examples_of_the_row_that_opens_something_show_its_value_and_end_a_long_one() {
    for (state, value) in STATES_OF_A_ROW_THAT_OPENS
        .into_iter()
        .zip(["~/", LONG_FOLDER])
    {
        let told = words_in(&format!("여는 줄/{state}"));

        let wanted = ["시작 폴더", "새 탭이 여기에서 열려요", value, "›"];
        assert_eq!(told, wanted, "{state}");
    }
    assert_eq!(LONG_FOLDER.chars().count(), 80);
    assert!(Document::of("여는 줄/긴 값").ends_with_an_ellipsis(LONG_FOLDER));
}

fn rows_and_commands_in(state: &str) -> Vec<usize> {
    let name = format!("설정 화면/{state}");
    let drawn = drawn_in(&plan_in(&shipped(), &name, Appearance::Light));
    let height_of_a_row = Some(Length::Points(52.0));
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
        ("고를 수 있음", [1, 2, 1, 1, 1, 2, 3, 3, 1, 1, 1, 2, 1, 1]),
        ("좁은 화면", [1, 2, 1, 1, 1, 2, 3, 3, 1, 1, 1, 2, 1, 1]),
        ("파일이 정한 값", [1, 2, 1, 1, 0, 0, 3, 3, 1, 1, 1, 2, 1, 1]),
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

fn samples_in(plan: &Plan) -> Vec<Area> {
    let drawn = drawn_in(plan).into_iter();
    let samples = drawn.filter(|drawn| drawn.node.place() == Some(PlaceName::TerminalSample));
    samples.map(|sample| sample.area).collect()
}

#[test]
fn the_examples_of_the_settings_hold_a_sample_in_the_background_of_the_terminal() {
    for state in ["고를 수 있음", "파일이 정한 값", "기본 설정을 쓰는 중"] {
        let name = format!("설정 화면/{state}");

        let samples = samples_in(&plan_in(&shipped(), &name, Appearance::Dark));

        let sizes: Vec<(f32, f32)> = samples
            .iter()
            .map(|area| (area.width, area.height))
            .collect();
        assert_eq!(sizes, [(600.0, 104.0)], "{state}");
    }
    let alone = Document::of("터미널 견본/빈 자리");
    assert!(alone.has_the_size((464, 104)), "{}", alone.whole);
    assert_eq!(alone.tells(), Vec::<String>::new());
    assert_eq!(alone.grounds_at_rest().last(), Some(&"#ffffff"));
}

#[test]
fn the_narrow_settings_show_the_head_and_the_rows_that_fit_under_it() {
    let shown = words_in("설정 화면/좁은 화면");

    assert_eq!(shown[..2], ["설정", "✕"]);
    let names = ["시작 폴더", "알림", "글꼴"];
    let are_shown = names.map(|name| shown.iter().any(|words| words == name));
    assert_eq!(are_shown, [true, true, false]);
}

#[test]
fn the_examples_of_the_window_show_their_tabs_and_regions() {
    assert_eq!(
        Document::of("창/탭 여럿").tells(),
        over_the_line_to_check(&SEVERAL_TABS)
    );
    assert_eq!(Document::of("창/탭 없음").tells(), between_the_lines(&[]));
    assert_eq!(
        Document::of("창/서랍 열림").tells(),
        between_the_lines(&[SHOWN, "로그인", "fix-login", "결제"])
    );
    let narrow = Document::of("창/좁은 창");
    let (without_the_last_tab, [_, _, _]) = SEVERAL_TABS.split_last_chunk().unwrap();
    assert_eq!(narrow.tells(), over_the_line_to_check(without_the_last_tab));
    assert!(narrow.has_the_size((480, 320)), "{}", narrow.whole);
}

#[test]
fn the_narrow_window_shows_the_first_three_of_its_five_rows_whole() {
    let plan = plan_in(&shipped(), "창/좁은 창", Appearance::Light);

    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    let rows = placed.filter(|placed| {
        let node = plan.node(placed.node).unwrap();
        node.on_double_click.is_some()
    });
    let are_whole: Vec<bool> = rows
        .map(|row| row.seen.is_some_and(|seen| seen == row.area))
        .collect();

    assert_eq!(are_whole, [true, true, true, false, false]);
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
    let raised_surface = "#222226";
    let page = "#18181a";
    for (name, (width, height), background) in [
        ("상태의 표시/오류", (30, 30), panel),
        ("단추/새 탭", (60, 40), panel),
        ("작은 단추/다른 폴더", (40, 40), panel),
        ("으뜸 단추/시작", (440, 40), panel),
        ("에이전트 목록/탭 없음", (240, 480), panel),
        ("탭 줄/탭 셋", (480, 36), panel),
        ("작은 단추/닫기", (40, 40), page),
        ("고르는 칸/고른 것", (90, 40), raised_surface),
        ("스위치/켬", (60, 40), raised_surface),
        ("크기 조절/14", (120, 40), raised_surface),
        ("설정의 줄/여럿 중 하나", (464, 52), raised_surface),
        ("여는 줄/시작 폴더", (464, 52), raised_surface),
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
