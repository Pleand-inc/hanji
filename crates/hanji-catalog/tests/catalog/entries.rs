#![cfg(test)]

use hanji_catalog::catalogue::{About, Head, Piece, Sentences, Slot, Standing};

use crate::world::committed;

fn told(head: &Head) -> String {
    assert_eq!(head.standing.value(), Some(&Standing::Ready));
    [&head.number, &head.name, &head.korean_name]
        .map(|held| held.value().unwrap().as_str())
        .join(" / ")
}

fn told_slot(slot: &Slot) -> String {
    let [holds, allows] = [&slot.holds, &slot.allows].map(|numbers| numbers.items().join(" "));
    format!("{}: [{holds}] [{allows}]", slot.told())
}

fn told_piece(piece: &Piece) -> (String, Vec<String>, String) {
    let slots = piece.slots().iter().map(told_slot).collect();
    let takes = piece.takes().unwrap_or_default().join(" ");
    (told(&piece.head), slots, takes)
}

fn component(number: &str) -> Piece {
    committed().component(number).unwrap().clone()
}

fn texts(face: &Sentences) -> Vec<String> {
    let sentences = face.items().iter();
    sentences
        .map(|sentence| sentence.text.value().unwrap().to_lowercase())
        .collect()
}

fn assert_a_text_says(face: &Sentences, words: &[&str]) {
    let texts = texts(face);
    assert!(
        texts
            .iter()
            .any(|text| words.iter().all(|word| text.contains(word))),
        "{words:?} in {texts:#?}"
    );
}

#[test]
fn the_committed_lists_hold_the_service_the_screen_and_the_scenarios() {
    let catalogue = committed();
    let services = catalogue.services.iter();
    let services: Vec<_> = services
        .map(|service| (told(&service.head), service.screens.items().join(" ")))
        .collect();
    let screens = catalogue.screens.iter();
    let screens: Vec<_> = screens
        .map(|screen| (told(&screen.head), screen.patterns.items().join(" ")))
        .collect();
    let scenarios = catalogue.scenarios.iter();
    let scenarios: Vec<_> = scenarios
        .map(|scenario| {
            let steps = scenario.steps.items().iter().map(|step| {
                [&step.target, &step.input]
                    .map(|number| number.value().unwrap().as_str())
                    .join(" ")
            });
            let steps: Vec<String> = steps.collect();
            let patterns = scenario.patterns.items().join(" ");
            (told(&scenario.head), steps.join(", "), patterns)
        })
        .collect();

    assert_eq!(services, [("G-1 / hanji / 한지".into(), "V-1".into())]);
    assert_eq!(screens, [("V-1 / Window / 창".into(), "P-1".into())]);
    assert_eq!(
        scenarios,
        [
            ("S-1 / Show another tab / 다른 탭 보기", "C-1 R-4"),
            ("S-2 / Open a tab / 새 탭 열기", "C-10 R-5"),
            ("S-3 / Rename a tab / 탭 이름 바꾸기", "C-1 R-6"),
            (
                "S-4 / Open a tab in another folder / 다른 폴더에 탭 열기",
                "C-11 R-5",
            ),
            ("S-5 / Move a tab / 탭 옮기기", "C-1 R-13"),
            (
                "S-6 / Choose an act for a tab / 탭에 할 일 고르기",
                "C-1 R-14",
            ),
            ("S-7 / Find a word / 글 찾기", "C-6 R-15"),
            ("S-8 / Change a setting / 설정 바꾸기", "C-7 R-5"),
            (
                "S-9 / Choose the folder of Claude / Claude 를 시작할 폴더 고르기",
                "C-12 R-5, C-13 R-5",
            ),
            ("S-10 / Find a command / 명령 찾기", "C-20 R-15, C-19 R-5"),
        ]
        .map(|(head, steps)| (head.into(), steps.into(), "P-1".into()))
    );
}

#[test]
fn the_committed_lists_hold_the_pattern_the_components_and_the_joining_rule() {
    let catalogue = committed();
    let pieces: Vec<_> = catalogue
        .pieces()
        .into_iter()
        .map(|(_, piece)| told_piece(piece))
        .collect();
    let joining = catalogue.joining_rules.iter();
    let joining: Vec<_> = joining
        .map(|rule| (told(&rule.head), rule.joins.items().join(" ")))
        .collect();

    let wanted: [(&str, &[&str], &str); 21] = [
        (
            "P-1 / Window frame / 창",
            &[
                "list: [C-4] [R-4 R-5 R-6 R-13 R-14]",
                "terminal: [] []",
                "drawer: [] []",
            ],
            "",
        ),
        (
            "C-1 / Row of the list / 목록의 줄",
            &["mark: [C-2] []"],
            "R-4 R-6 R-13 R-14",
        ),
        ("C-2 / Mark of a state / 상태의 표시", &[], ""),
        ("C-3 / Button / 단추", &[], "R-5"),
        (
            "C-4 / Agent list / 에이전트 목록",
            &[
                "rows: [C-1] [R-4 R-6 R-13 R-14]",
                "head: [C-10 C-11] [R-5]",
                "foot: [C-10] [R-5]",
            ],
            "R-4 R-5 R-6 R-13 R-14",
        ),
        ("C-5 / Tab bar / 탭 줄", &["end: [C-3] [R-5]"], "R-4 R-5"),
        ("C-6 / Find bar / 찾기 줄", &[], "R-15"),
        ("C-7 / Choice / 고르는 칸", &[], "R-5"),
        (
            "C-8 / Row of a setting / 설정의 줄",
            &["control: [C-7 C-15 C-16] [R-5]"],
            "R-5",
        ),
        (
            "C-9 / Settings / 설정 화면",
            &[
                "head: [C-11] [R-5]",
                "sample: [C-18] []",
                "rows: [C-8 C-17] [R-5]",
            ],
            "R-5",
        ),
        ("C-10 / Line of the list / 목록의 단추", &[], "R-5"),
        ("C-11 / Small button / 작은 단추", &[], "R-5"),
        ("C-12 / Row of a folder / 폴더의 줄", &[], "R-5"),
        ("C-13 / Main button / 으뜸 단추", &[], "R-5"),
        (
            "C-14 / First start / 처음 화면",
            &[
                "folders: [C-12] [R-5]",
                "other: [C-12] [R-5]",
                "foot: [C-13] [R-5]",
            ],
            "R-5",
        ),
        ("C-15 / Switch / 스위치", &[], "R-5"),
        ("C-16 / Steps of a size / 크기 조절", &[], "R-5"),
        ("C-17 / Row that opens something / 여는 줄", &[], "R-5"),
        ("C-18 / Sample of the terminal / 터미널 견본", &[], ""),
        ("C-19 / Row of a command / 명령의 줄", &[], "R-5"),
        (
            "C-20 / Command palette / 명령 찾기",
            &["rows: [C-19] [R-5]"],
            "R-5 R-15",
        ),
    ];
    let wanted = wanted.map(|(head, slots, takes)| {
        let slots = slots.iter().map(|slot| (*slot).to_owned()).collect();
        (head.to_owned(), slots, takes.to_owned())
    });
    assert_eq!(pieces, wanted);
    assert_eq!(
        joining,
        [(
            "J-1 / Slot and meaning / 자리와 입력의 뜻".into(),
            "P-1 C-1 C-4 C-5 C-8 C-9 C-14 C-20".into()
        )]
    );
}

#[test]
fn the_faces_and_the_joining_rule_say_what_the_requirement_asks() {
    let catalogue = committed();
    let frame = catalogue.patterns.first().unwrap();
    let behavior = &frame.behavior.value().unwrap().sentences;
    let joining = catalogue.joining_rules.first().unwrap();

    for region in ["slot terminal", "slot drawer"] {
        assert_a_text_says(
            behavior,
            &[
                region,
                "the keys and the clicks",
                "go to",
                "program",
                "no component",
            ],
        );
        let of_the_region = behavior.items().iter().filter(|sentence| {
            let text = sentence.text.value().unwrap();
            text.contains(region)
        });
        for sentence in of_the_region {
            let mut points = sentence.points.items().iter();
            assert!(!points.any(|point| point.starts_with("C-")));
        }
    }
    assert_a_text_says(
        &component("C-5").usage,
        &["the default window does not place it"],
    );
    for words in [
        ["the name is being edited", "no example shows that row"],
        ["the row is dragged", "no example shows the row"],
    ] {
        assert_a_text_says(&component("C-1").states, &words);
    }
    for number in ["C-3", "C-7"] {
        assert_a_text_says(
            &component(number).user_must_keep,
            &["words", "have to fit", "width"],
        );
    }
    assert_a_text_says(
        &component("C-13").user_must_keep,
        &["a screen holds one at most"],
    );
    assert_eq!(
        joining.text.value().unwrap().text.value().unwrap(),
        "A component goes into a slot only when the slot allows each meaning that the component \
         takes."
    );
}

#[test]
fn the_switch_says_for_which_settings_it_stands_and_points_to_the_choice_for_others() {
    let kept = component("C-15").user_must_keep;

    let mut sentences = kept.items().iter();
    let of_the_choice = sentences.find(|sentence| {
        let mut points = sentence.points.items().iter();
        points.any(|point| point == "C-7")
    });
    let text = of_the_choice.unwrap().text.value().unwrap();
    for words in [
        "two values that are read as on and off",
        "A setting with other values has choices",
    ] {
        assert!(text.contains(words), "{text}");
    }
}

#[test]
fn the_frame_points_to_what_the_app_lays_over_it() {
    let catalogue = committed();
    let frame = catalogue.patterns.first().unwrap();
    let behavior = &frame.behavior.value().unwrap().sentences;

    for (number, words) in [
        ("C-6", "the app lays the find bar over the terminal"),
        ("C-9", "the app lays them in the place of the terminals"),
        ("C-14", "the app lays the first start over the whole window"),
        (
            "C-20",
            "the app lays the command palette over the upper half of the window",
        ),
    ] {
        let mut sentences = behavior.items().iter();
        let of_the_component = sentences.find(|sentence| {
            let mut points = sentence.points.items().iter();
            points.any(|point| point == number)
        });
        let text = of_the_component.unwrap().text.value().unwrap();
        assert!(text.contains(words), "{text}");
    }
}

#[test]
fn the_faces_of_the_row_and_of_the_mark_say_what_is_shown_and_what_is_read() {
    let row = component("C-1");
    let mark = component("C-2");

    assert_a_text_says(
        &row.content,
        &[
            "shows the name and the place text",
            "before the place text the words of a state that asks for the person",
            "no words of another state",
        ],
    );
    let read = texts(&row.accessibility).into_iter();
    let mut read = read.filter(|text| text.contains("the row is read"));
    let read = read.next().unwrap();
    let places = ["name of the tab", "place text", "words of its state"]
        .map(|part| read.find(part).unwrap());
    assert!(places.is_sorted(), "{read}");
    assert!(read.contains("in that order"), "{read}");
    assert_a_text_says(
        &mark.user_must_keep,
        &[
            "the thing that holds the mark has the words of the state in its own name",
            "the mark shows none",
            "the four kinds of waiting share one sign",
        ],
    );
}

#[test]
fn the_committed_shared_rules_are_those_of_the_requirement() {
    let rules: Vec<_> = committed()
        .shared_rules
        .iter()
        .map(|rule| {
            let about = *rule.about.value().unwrap();
            let criterion = rule.criterion.value().cloned().unwrap_or_default();
            (told(&rule.head), about, criterion)
        })
        .collect();

    let wanted = [
        ("R-1 / Pointer and keys / 포인터와 키", About::Input, ""),
        (
            "R-2 / A double click and a hover only add / 두 번 누르기와 호버는 더하기만",
            About::Input,
            "",
        ),
        (
            "R-3 / A key goes to one place / 키는 한 곳으로",
            About::Input,
            "",
        ),
        ("R-4 / View / 보기", About::Meaning, ""),
        ("R-5 / Run / 실행", About::Meaning, ""),
        ("R-6 / Start editing / 편집 시작", About::Meaning, ""),
        (
            "R-7 / Contrast of text / 글자의 대비",
            About::Accessibility,
            "1.4.3",
        ),
        (
            "R-8 / More than colour / 색만으로 말하지 않기",
            About::Accessibility,
            "1.4.1",
        ),
        (
            "R-9 / Size of a target / 누를 것의 크기",
            About::Accessibility,
            "2.5.8",
        ),
        (
            "R-10 / Name of a target / 누를 것의 이름",
            About::Accessibility,
            "4.1.2",
        ),
        ("R-11 / Korean / 한국어", About::Text, ""),
        (
            "R-12 / A new value moves nothing / 새 값은 자리를 옮기지 않기",
            About::Look,
            "",
        ),
        ("R-13 / Move / 옮기기", About::Meaning, ""),
        ("R-14 / Open a menu / 메뉴 열기", About::Meaning, ""),
        ("R-15 / Type / 글 쓰기", About::Meaning, ""),
    ];
    assert_eq!(
        rules,
        wanted.map(|(head, about, criterion)| (head.to_owned(), about, criterion.to_owned()))
    );
}
