use std::env::consts::EXE_SUFFIX;
use std::env::temp_dir;
use std::fs;
use std::process;

use hanji_app::own_look::Touch;
use hanji_app::without_a_holder::{Places, Reason, WithoutAHolder};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::{Button, Modifiers, Mouse, MousePhase};

use crate::world::{BACKGROUND, TEXT, colors, window};

const REASONS: [Reason; 5] = [
    Reason::HolderNotStarted,
    Reason::HolderSwitchedOff,
    Reason::VersionNotCommon,
    Reason::TooManyViewers,
    Reason::ProgramMissing,
];

fn places() -> Places {
    Places::within(Area::at_the_origin(window().size), 1.25)
}

fn mouse(phase: MousePhase, point: Point) -> Mouse {
    Mouse {
        phase,
        button: Button::Left,
        clicks: 1,
        modifiers: Modifiers(0),
        point,
        milliseconds: 0,
    }
}

fn texts_of(without: WithoutAHolder) -> Vec<String> {
    without
        .shapes(&places(), (&colors(), Touch::AtRest))
        .into_iter()
        .filter_map(|shape| {
            if let Shape::Text { text, .. } = shape {
                Some(text)
            } else {
                None
            }
        })
        .collect()
}

fn color_of_the_button(without: WithoutAHolder) -> Option<Color> {
    without
        .shapes(&places(), (&colors(), Touch::AtRest))
        .into_iter()
        .find_map(|shape| {
            if let Shape::Fill { color, .. } = shape {
                Some(color)
            } else {
                None
            }
        })
}

#[test]
fn each_reason_is_shown_whole_above_the_button() {
    let expected = [
        "터미널을 시작하지 못했어요. 다시 시도해 주세요",
        "hanji가 꺼져 있어요. 시스템 설정의 로그인 항목에서 hanji를 켜 주세요",
        "앱과 터미널의 버전이 맞지 않아요. hanji를 새 버전으로 설치해 주세요",
        "한 번에 16곳에서 볼 수 있어요. 다른 창을 닫고 다시 시도해 주세요",
        "앱에 필요한 파일이 없어요. hanji를 다시 설치해 주세요",
    ];
    for (reason, text) in REASONS.into_iter().zip(expected) {
        let texts = texts_of(WithoutAHolder::because_of(reason));
        let [first, second, button] = texts.try_into().unwrap();
        assert_eq!(format!("{first} {second}"), text);
        assert_eq!(button, "다시 시도");
    }
}

#[test]
fn the_second_sentence_stands_below_the_first() {
    for reason in REASONS {
        let shapes =
            WithoutAHolder::because_of(reason).shapes(&places(), (&colors(), Touch::AtRest));
        let [
            Shape::Text { area: first, .. },
            Shape::Text { area: second, .. },
            ..,
        ] = &shapes[..]
        else {
            panic!("{shapes:?} does not begin with two texts");
        };
        assert!(second.y >= first.y + first.height, "{first:?} {second:?}");
    }
}

#[test]
fn a_press_and_a_release_on_the_button_begin_one_try() {
    let mut without = WithoutAHolder::because_of(Reason::HolderNotStarted);
    let on_the_button = places().point_in_the_button();
    let press = mouse(MousePhase::Press, on_the_button);
    let release = mouse(MousePhase::Release, on_the_button);
    assert!(!without.begins_a_try_with(press, &places()));
    assert!(without.begins_a_try_with(release, &places()));
    assert!(!without.begins_a_try_with(press, &places()));
    assert!(!without.begins_a_try_with(release, &places()));
}

#[test]
fn no_try_begins_when_one_of_both_is_beside_the_button_or_of_another_button() {
    let on_the_button = places().point_in_the_button();
    let beside = Point { x: 1.0, y: 1.0 };
    let of_the_right_button = |phase| Mouse {
        button: Button::Right,
        ..mouse(phase, on_the_button)
    };
    let clicks = [
        [
            mouse(MousePhase::Press, on_the_button),
            mouse(MousePhase::Release, beside),
        ],
        [
            mouse(MousePhase::Press, beside),
            mouse(MousePhase::Release, on_the_button),
        ],
        [
            of_the_right_button(MousePhase::Press),
            of_the_right_button(MousePhase::Release),
        ],
    ];
    for click in clicks {
        let mut without = WithoutAHolder::because_of(Reason::HolderNotStarted);
        let begins = click.map(|event| without.begins_a_try_with(event, &places()));
        assert_eq!(begins, [false, false]);
    }
}

#[test]
fn the_button_is_pale_and_no_button_for_voice_over_while_a_try_runs() {
    let mut without = WithoutAHolder::because_of(Reason::HolderNotStarted);
    let kinds = |without: &WithoutAHolder| -> Vec<ElementKind> {
        without
            .elements(&places())
            .into_iter()
            .map(|element| element.kind)
            .collect()
    };
    assert_eq!(kinds(&without), [ElementKind::Text, ElementKind::Button]);
    assert_eq!(color_of_the_button(without), Some(TEXT.opaque()));
    assert!(without.begins_a_try());
    assert!(!without.begins_a_try());
    assert_eq!(kinds(&without), [ElementKind::Text, ElementKind::Text]);
    assert_eq!(
        color_of_the_button(without),
        Some(TEXT.halfway_to(BACKGROUND).opaque())
    );
}

#[test]
fn everything_lies_in_the_smallest_window() {
    let smallest = Size {
        width: 480.0,
        height: 320.0,
    };
    let area = Area::at_the_origin(smallest);
    let places = Places::within(area, 1.25);
    let without = WithoutAHolder::because_of(Reason::HolderSwitchedOff);
    for element in without.elements(&places) {
        let Area {
            x,
            y,
            width,
            height,
        } = element.area;
        assert!(x >= 0.0 && x + width <= smallest.width);
        assert!(y >= 0.0 && y + height <= smallest.height);
    }
}

#[test]
fn a_folder_without_the_program_of_the_holder_lacks_a_file() {
    let folder = temp_dir().join(format!("hanji-app-{}", process::id()));
    fs::create_dir_all(&folder).unwrap();
    assert_eq!(
        Reason::without_a_connection(&folder),
        Reason::ProgramMissing
    );
    fs::write(folder.join(format!("hanji-holder{EXE_SUFFIX}")), "").unwrap();
    assert_eq!(
        Reason::without_a_connection(&folder),
        Reason::HolderNotStarted
    );
    fs::remove_dir_all(&folder).unwrap();
}
