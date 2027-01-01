#![cfg(test)]

use hanji_app::others::panel::FIRST_NUMBER_OF_THE_PANEL;
use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::picture::{Item, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Appearance, Clipboard};
use hanji_configuration::shipped::{ClaudeCommands, Shipped};
use hanji_protocol::trust::StandingOfARelay;
use hanji_trust::{GroupKind, Record};

use super::codes::is_approved_and_does_not_join;
use super::device::{Device, Person};
use super::pairing::shown_code;
use super::renewing::administers_places_approved;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers, record_founded_by};
use crate::drawn::{fills_of, labels, last_picture, opaque};
use crate::names::field;
use crate::pressed_keys::{ESCAPE, command, named};

const OF_A_COLLEAGUE: &str = "지수의 맥";
const THIS_COMPUTER: &str = "이 컴퓨터";
const TITLE_OF_THE_LIST: &str = "컴퓨터 선택";
const CLOSE: &str = "닫기";
const OWN_DEVICES: &str = "내 기기";
const ORGANIZATION: &str = "플랜드";
const FOUND_THE_OWN_GROUP: &str = "내 기기 만들기";
const FOUND_AN_ORGANIZATION: &str = "조직 만들기";
const ENTER_A_CODE: &str = "코드 입력";
const SET_UP_ANEW: &str = "연결 설정 새로 하기";
const MANAGE: &str = "관리";
const ADD: &str = "기기 추가";
const RENEW: &str = "연장";
const LEAVE: &str = "조직에서 나가기";
const COPY: &str = "복사";
const IS_OFF: &str = "다른 기기에서 열기가 꺼져 있어요";
const NAME_OF_THE_RELAY: &str = "relay.example.org";
const LINE_OF_THE_RELAY: &str = "중계 서버 relay.example.org";
const NOT_ADMITTED: &str = "중계 서버가 이 그룹을 받지 않아요.";
const LEAST_CONTRAST: f64 = 4.5;
pub const WINDOW: (f32, f32) = (900.0, 1_200.0);
const LOW_WINDOW: (f32, f32) = (900.0, 400.0);
const HALF_A_POINT: f32 = 0.5;

fn is_shown_in(others: &mut WorldWithOthers, (width, height): (f32, f32)) {
    others.world.change_the_window(|window| {
        window.size.width = width;
        window.size.height = height;
    });
    others.open_the_list();
    others.steps(2);
}

pub fn opened(names: &[&str], window: (f32, f32)) -> WorldWithOthers {
    let mut others = WorldWithOthers::as_shipped(names);
    is_shown_in(&mut others, window);
    others
}

fn is_in_the_organization_of_a_colleague(others: &mut WorldWithOthers) {
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = others.trust.own.clone();
    let people: Vec<&Person> = vec![&own];
    let record = record_founded_by(&colleague, (GroupKind::Organization, &people));
    others.trust.organization = Some(record);
    others.trust.tell_everything();
    others.steps(2);
}

pub fn whole_panel(others: &WorldWithOthers) -> Area {
    let mut elements = others.world.elements().iter();
    let panel = elements.find(|element| element.number == FIRST_NUMBER_OF_THE_PANEL);
    panel.unwrap().area
}

pub fn elements_of_the_panel(others: &WorldWithOthers) -> Vec<(String, Area)> {
    let elements = others.world.elements().iter();
    elements
        .filter(|element| element.number > FIRST_NUMBER_OF_THE_PANEL)
        .map(|element| (element.label.clone(), element.area))
        .collect()
}

pub fn after(others: &WorldWithOthers, (row, label): (&str, &str)) -> Area {
    let elements = elements_of_the_panel(others).into_iter();
    elements
        .skip_while(|(held, _)| !held.starts_with(row))
        .find(|(held, _)| held.starts_with(label))
        .unwrap()
        .1
}

pub fn place(others: &WorldWithOthers, label: &str) -> Area {
    after(others, ("", label))
}

pub fn row_in_the_settings(others: &WorldWithOthers, name: &str) -> (Area, Vec<String>) {
    let elements = elements_of_the_panel(others);
    let in_the_settings = elements
        .iter()
        .skip_while(|(label, _)| label != IS_OFF)
        .collect::<Vec<_>>();
    let row = in_the_settings
        .iter()
        .find(|(label, _)| label == name)
        .unwrap()
        .1;
    let inside = in_the_settings
        .iter()
        .filter(|(label, area)| label != name && holds(row, *area))
        .map(|(label, _)| label.clone())
        .collect();
    (row, inside)
}

#[derive(Clone, PartialEq, Debug)]
pub struct Words {
    area: Area,
    look: TextLook,
    pub color: Color,
}

pub fn words_of(others: &WorldWithOthers, wanted: &str) -> Words {
    let whole = whole_panel(others);
    let items = last_picture(&others.world).items.iter();
    let of_the_panel =
        items.skip_while(|item| !matches!(item, Item::Fill { area, .. } if *area == whole));
    let mut held = of_the_panel.filter_map(|item| {
        if let Item::Label {
            area,
            look,
            color,
            text,
            ..
        } = item
        {
            (text == wanted).then_some(Words {
                area: *area,
                look: *look,
                color: *color,
            })
        } else {
            None
        }
    });
    held.next().unwrap()
}

fn holds(outer: Area, inner: Area) -> bool {
    outer.x <= inner.x
        && outer.y <= inner.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

fn meet(one: Area, other: Area) -> bool {
    one.x < other.x + other.width
        && other.x < one.x + one.width
        && one.y < other.y + other.height
        && other.y < one.y + one.height
}

fn fills(others: &WorldWithOthers) -> Vec<(Area, f32, Color)> {
    let items = last_picture(&others.world).items.iter();
    items
        .filter_map(|item| {
            if let Item::Fill {
                area,
                radius,
                color,
            } = item
            {
                Some((*area, *radius, *color))
            } else {
                None
            }
        })
        .collect()
}

fn edge_at(others: &WorldWithOthers, wanted: Area) -> Option<(f32, Color, f32)> {
    let mut items = last_picture(&others.world).items.iter();
    items.find_map(|item| {
        if let Item::Outline {
            area,
            radius,
            color,
            thickness,
        } = item
        {
            (*area == wanted).then_some((*radius, *color, *thickness))
        } else {
            None
        }
    })
}

fn surface_under(others: &WorldWithOthers, row: Area) -> (Area, f32, Color) {
    let title = place(others, TITLE_OF_THE_LIST);
    let mut below_the_title = fills(others)
        .into_iter()
        .filter(|(area, ..)| area.y > title.y && holds(*area, row));
    below_the_title.next().unwrap()
}

fn lines_on(others: &WorldWithOthers, surface: Area) -> Vec<Color> {
    let lines = fills(others).into_iter();
    lines
        .filter(|(area, ..)| area.height <= 1.0 && holds(surface, *area))
        .map(|(.., color)| color)
        .collect()
}

pub fn color_inside(others: &WorldWithOthers, row: Area) -> Option<Color> {
    let mut inside = fills(others)
        .into_iter()
        .filter(|(area, ..)| area.height > 30.0 && *area != row && holds(row, *area));
    inside.next().map(|(.., color)| color)
}

fn is_filled(others: &WorldWithOthers, label: &str) -> bool {
    !fills_of(last_picture(&others.world), place(others, label)).is_empty()
}

fn middle_of(area: Area) -> Point {
    Point {
        x: area.x + area.width / 2.0,
        y: area.y + area.height / 2.0,
    }
}

pub fn digits_of_this_computer(others: &WorldWithOthers) -> String {
    let elements = elements_of_the_panel(others).into_iter();
    let mut digits = elements.filter_map(|(label, _)| {
        let digits = label.strip_prefix("이 컴퓨터. ");
        digits.map(str::to_owned)
    });
    digits.next().unwrap()
}

#[test]
fn the_panel_has_the_measures_of_the_default_configuration() {
    let others = opened(&[AT_WORK], WINDOW);
    let sizes = [TITLE_OF_THE_LIST, OWN_DEVICES, AT_WORK, MANAGE].map(|text| {
        let look = words_of(&others, text).look;
        (look.size, look.is_bold)
    });
    assert_eq!(
        sizes,
        [(16.0, true), (13.0, true), (13.0, false), (12.0, false)]
    );
    let close = place(&others, CLOSE);
    assert_eq!([close.height, close.width], [28.0, 56.0]);
    assert!(place(&others, AT_WORK).height >= 46.0);
    let [first, second] = [FOUND_AN_ORGANIZATION, ENTER_A_CODE].map(|text| place(&others, text));
    assert!((second.x - first.x - first.width - 8.0).abs() < 0.01);
    let (surface, radius, _) = surface_under(&others, place(&others, AT_WORK));
    assert_eq!(radius.to_bits(), 10.0f32.to_bits());
    for (area, radius) in [(close, 6.0), (surface, 10.0)] {
        let edge = edge_at(&others, area).map(|(radius, _, thickness)| (radius, thickness));
        assert_eq!(edge, Some((radius, 1.0)));
    }
}

#[test]
fn the_digits_of_a_code_are_the_largest_text() {
    let mut others = opened(&[AT_WORK], WINDOW);
    let code = shown_code(&mut others).shown().to_string();
    let look = words_of(&others, &code).look;
    assert_eq!((look.size, look.is_bold), (28.0, true));
}

fn heights_of(others: &WorldWithOthers, labels: [&str; 2]) -> [f32; 2] {
    labels.map(|label| {
        let elements = others.world.elements().iter();
        let mut from_the_end = elements.rev();
        let element = from_the_end.find(|element| element.label == label);
        element.unwrap().area.height
    })
}

#[test]
fn sizes_that_the_person_sets_do_not_reach_what_the_app_draws() {
    let mut shipped = Shipped::with_the_default(ClaudeCommands::default());
    let mut files = shipped.files.iter_mut();
    let tokens = files.find(|file| file.name == "tokens.scm").unwrap();
    for (committed, set) in [
        ("size-control 28", "size-control 36"),
        ("size-line 32", "size-line 36"),
        ("size-button 56", "size-button 70"),
        ("size-row 46", "size-row 60"),
        ("text-name 13", "text-name 15"),
        ("text-small 12", "text-small 14"),
        ("spacing-in-row 8", "spacing-in-row 12"),
        ("radius-control 6", "radius-control 2"),
        ("radius-group 10", "radius-group 4"),
    ] {
        assert!(tokens.text.contains(committed), "{committed}");
        tokens.text = tokens.text.replace(committed, set);
    }
    let mut others = WorldWithOthers::with_the_files(shipped, &[AT_WORK]);
    is_shown_in(&mut others, WINDOW);
    let close = place(&others, CLOSE);
    assert_eq!([close.height, close.width], [28.0, 56.0]);
    assert_eq!(
        edge_at(&others, close).unwrap().0.to_bits(),
        6.0f32.to_bits()
    );
    let (.., radius, _) = surface_under(&others, place(&others, AT_WORK));
    assert_eq!(radius.to_bits(), 10.0f32.to_bits());
    let sizes = [AT_WORK, MANAGE].map(|text| words_of(&others, text).look.size);
    assert_eq!(sizes, [13.0, 12.0]);
    assert_eq!(heights_of(&others, [CLOSE, "새 탭"]), [28.0, 36.0]);

    others.press(CLOSE);
    others.world.press_and_let_go(command("v"));
    others
        .world
        .give_the_clipboard(Clipboard::Text("하나\n둘".to_owned()));
    assert_eq!(heights_of(&others, ["취소", "새 탭"]), [28.0, 36.0]);
}

#[test]
fn a_button_is_wider_than_its_words() {
    let others = opened(&[], WINDOW);
    let drawn_syllable = if cfg!(windows) { 1.0 } else { 0.865 };
    let drawn_words = (8.0 * drawn_syllable + 3.0 * 0.275) * 12.0;
    assert!(place(&others, SET_UP_ANEW).width - drawn_words >= 24.0);
}

#[test]
fn rows_that_follow_each_other_stand_on_one_surface_under_their_title() {
    let mut others = opened(&[AT_WORK, LAPTOP], WINDOW);
    is_in_the_organization_of_a_colleague(&mut others);
    let [at_work, laptop, of_a_colleague] =
        [AT_WORK, LAPTOP, OF_A_COLLEAGUE].map(|name| surface_under(&others, place(&others, name)));
    assert_eq!(at_work, laptop);
    assert_ne!(at_work, of_a_colleague);
    assert_eq!(lines_on(&others, at_work.0).len(), 1);
    assert_eq!(lines_on(&others, of_a_colleague.0).len(), 0);
    let start = words_of(&others, TITLE_OF_THE_LIST).area.x;
    for text in [
        AT_WORK,
        OF_A_COLLEAGUE,
        OWN_DEVICES,
        ORGANIZATION,
        LINE_OF_THE_RELAY,
    ] {
        let begins = words_of(&others, text).area.x;
        assert_eq!(begins.to_bits(), start.to_bits(), "{text}");
    }
}

#[test]
fn the_row_of_the_shown_computer_is_filled_inside_its_surface() {
    let mut others = opened(&[AT_WORK], WINDOW);
    let are_filled = |others: &WorldWithOthers| {
        [THIS_COMPUTER, AT_WORK].map(|row| color_inside(others, place(others, row)).is_some())
    };
    assert_eq!(are_filled(&others), [true, false]);
    let digits = words_of(&others, &digits_of_this_computer(&others));
    let name = words_of(&others, THIS_COMPUTER);
    assert_eq!(name.area.x.to_bits(), digits.area.x.to_bits());
    assert!(name.area.y + name.area.height <= digits.area.y);
    assert!(digits.look.size < name.look.size);
    assert_ne!(digits.color, name.color);

    others.press(CLOSE);
    others.attach_to(AT_WORK);
    others.open_the_list();
    others.steps(2);
    assert_eq!(are_filled(&others), [false, true]);
}

fn lines_of_the_row(others: &WorldWithOthers, row: Area) -> Vec<(Area, String)> {
    let held = labels(last_picture(&others.world)).into_iter();
    held.filter(|(area, text)| holds(row, *area) && *text != MANAGE)
        .map(|(area, text)| (area, text.to_owned()))
        .collect()
}

#[test]
fn a_long_note_goes_on_below_and_does_not_reach_the_button_of_its_row() {
    let (mut others, _) = is_approved_and_does_not_join();
    others.press(CLOSE);
    is_shown_in(&mut others, (600.0, 1_200.0));
    let row = place(&others, LAPTOP);
    let button = after(&others, (LAPTOP, MANAGE));
    let lines = lines_of_the_row(&others, row);
    assert_eq!(lines[0].1, LAPTOP);
    let note = &lines[1..];
    assert!(note.len() > 1, "{lines:?}");
    assert!(
        note.iter()
            .all(|(area, _)| area.x + area.width <= button.x && area.y > lines[0].0.y)
    );
    let of_the_note = words_of(&others, &note[0].1);
    let name = words_of(&others, LAPTOP);
    assert!(of_the_note.look.size < name.look.size && of_the_note.color != name.color);
    assert!((middle_of(button).y - middle_of(row).y).abs() < HALF_A_POINT);
}

#[test]
fn a_long_name_goes_on_below() {
    let name = [
        "거실에",
        "있는",
        "오래된",
        "책상",
        "위의",
        "커다란",
        "컴퓨터",
    ]
    .repeat(3)
    .join(" ");
    let name: String = name.chars().take(60).collect();
    let others = opened(&[&name], WINDOW);
    let row = place(&others, &name);
    let button = after(&others, (&name, MANAGE));
    let lines = lines_of_the_row(&others, row);
    assert!(lines.len() > 1, "{lines:?}");
    assert!(
        lines
            .iter()
            .all(|(area, _)| area.x + area.width <= button.x)
    );
}

#[test]
fn buttons_that_leave_no_room_for_the_words_stand_below_them_in_the_row() {
    let mut others = WorldWithOthers::as_shipped(&[]);
    administers_places_approved(&mut others, &[70]);
    is_shown_in(&mut others, (420.0, 1_200.0));
    let (row, inside) = row_in_the_settings(&others, ORGANIZATION);
    let buttons = [ADD, RENEW, LEAVE].map(|label| {
        assert!(inside.contains(&label.to_owned()), "{label} in {inside:?}");
        after(&others, (IS_OFF, label))
    });
    let words = lines_of_the_row(&others, row)
        .into_iter()
        .filter(|(_, text)| ![ADD, RENEW, LEAVE].contains(&text.as_str()));
    for (area, text) in words {
        assert!(
            buttons
                .iter()
                .all(|button| area.y + area.height <= button.y),
            "{text}"
        );
    }
    let [add, renew, leave] = buttons;
    assert!(!meet(add, renew) && !meet(renew, leave) && !meet(add, leave));
}

#[test]
fn a_list_longer_than_the_window_is_closed_beside_its_title_without_scrolling() {
    let names: Vec<String> = (1..=12).map(|number| format!("맥 {number}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut others = opened(&names, LOW_WINDOW);
    let read_first: Vec<String> = elements_of_the_panel(&others)
        .into_iter()
        .take(2)
        .map(|(label, _)| label)
        .collect();
    assert_eq!(read_first, [TITLE_OF_THE_LIST, CLOSE]);
    let [title, close] = [TITLE_OF_THE_LIST, CLOSE].map(|label| place(&others, label));
    assert!(close.x >= title.x + title.width);
    assert!((middle_of(close).y - middle_of(title).y).abs() < HALF_A_POINT);
    others.world.click(1, (middle_of(close), &[]));
    others.steps(2);
    assert!(!others.panel_shows(TITLE_OF_THE_LIST));

    others.open_the_list();
    assert!(others.panel_shows(TITLE_OF_THE_LIST));
    let shown = elements_of_the_panel(&others);
    assert!(shown.iter().all(|(label, _)| label != TITLE_OF_THE_LIST));
    others.world.press_and_let_go(named(ESCAPE));
    others.steps(2);
    assert_eq!(elements_of_the_panel(&others), []);
}

#[test]
fn a_button_that_acts_on_a_group_stands_in_the_row_of_the_group() {
    let mut others = WorldWithOthers::as_shipped(&[AT_WORK]);
    administers_places_approved(&mut others, &[70]);
    is_shown_in(&mut others, WINDOW);
    let (_, of_the_own_devices) = row_in_the_settings(&others, OWN_DEVICES);
    assert_eq!(of_the_own_devices, [ADD]);
    let (_, of_the_organization) = row_in_the_settings(&others, ORGANIZATION);
    let [ends_soon, only_administrator, ..] = &of_the_organization[..] else {
        panic!("{of_the_organization:?}");
    };
    assert_eq!(ends_soon, "30일 안에 자리가 끝나는 기기가 1대 있어요");
    assert!(only_administrator.starts_with("이 컴퓨터가 하나뿐인 관리자예요."));
    assert_eq!(of_the_organization[2..], [ADD, RENEW, LEAVE]);
}

#[test]
fn a_member_that_is_no_administrator_can_only_leave() {
    let mut others = opened(&[], WINDOW);
    is_in_the_organization_of_a_colleague(&mut others);
    let (_, inside) = row_in_the_settings(&others, ORGANIZATION);
    assert_eq!(inside, [LEAVE]);
}

fn identity_of(record: Option<&Record>) -> String {
    let bytes = record.unwrap().group();
    let digits = bytes.bytes().iter().map(|byte| format!("{byte:02x}"));
    digits.collect()
}

#[test]
fn a_group_that_the_relay_refuses_has_its_identity_in_the_next_row() {
    let mut others = opened(&[AT_WORK], WINDOW);
    is_in_the_organization_of_a_colleague(&mut others);
    for kind in [GroupKind::Personal, GroupKind::Organization] {
        let refused = StandingOfARelay::Refused("group not admitted".to_owned());
        others.trust.tell_of_the_relay(kind, refused);
    }
    others.steps(2);
    let rows = elements_of_the_panel(&others);
    let in_the_settings = rows.iter().skip_while(|(label, _)| label != IS_OFF);
    let labels: Vec<&str> = in_the_settings.map(|(label, _)| label.as_str()).collect();
    let records = [&others.trust.personal, &others.trust.organization];
    for (name, record) in [OWN_DEVICES, ORGANIZATION].into_iter().zip(records) {
        let mut from_the_row = labels.iter().skip_while(|label| **label != name).skip(1);
        let refusal = from_the_row.find(|label| label.starts_with(NOT_ADMITTED));
        assert!(refusal.is_some(), "{labels:?}");
        let identity = from_the_row.next().unwrap().replace(' ', "");
        assert_eq!(identity, identity_of(record.as_ref()));
        assert_eq!(from_the_row.next(), Some(&COPY));
    }
}

#[test]
fn the_buttons_that_begin_a_connection_stand_beside_each_other() {
    let others = opened(&[], WINDOW);
    let [own, organization, code] = [FOUND_THE_OWN_GROUP, FOUND_AN_ORGANIZATION, ENTER_A_CODE]
        .map(|label| place(&others, label));
    assert_eq!([organization.y, code.y], [own.y; 2]);
    assert!(own.x + own.width < organization.x && organization.x + organization.width < code.x);
    let are_filled = [
        FOUND_THE_OWN_GROUP,
        FOUND_AN_ORGANIZATION,
        ENTER_A_CODE,
        SET_UP_ANEW,
    ]
    .map(|label| is_filled(&others, label));
    assert_eq!(are_filled, [true, false, false, false]);
    let above = place(&others, IS_OFF);
    let anew = place(&others, SET_UP_ANEW);
    assert!(anew.y - (own.y + own.height) > own.y - (above.y + above.height));
}

#[test]
fn a_computer_in_a_group_offers_what_it_lacks_and_no_first_choice() {
    let of_the_own_group: &[&str] = &[AT_WORK];
    for (own_devices, is_in_an_organization, offered) in [
        (
            of_the_own_group,
            false,
            vec![FOUND_AN_ORGANIZATION, ENTER_A_CODE],
        ),
        (&[], true, vec![FOUND_THE_OWN_GROUP, ENTER_A_CODE]),
        (of_the_own_group, true, vec![ENTER_A_CODE]),
    ] {
        let mut others = opened(own_devices, WINDOW);
        if is_in_an_organization {
            is_in_the_organization_of_a_colleague(&mut others);
        }
        let elements = elements_of_the_panel(&others);
        let shown: Vec<&str> = elements
            .iter()
            .map(|(label, _)| label.as_str())
            .filter(|label| {
                [FOUND_THE_OWN_GROUP, FOUND_AN_ORGANIZATION, ENTER_A_CODE].contains(label)
            })
            .collect();
        assert_eq!(shown, offered);
        let line = place(&others, ENTER_A_CODE).y;
        for label in offered {
            assert_eq!(place(&others, label).y.to_bits(), line.to_bits());
            assert!(!is_filled(&others, label), "{label}");
        }
        assert!(!is_filled(&others, SET_UP_ANEW));
    }
}

#[test]
fn a_button_without_room_beside_the_others_begins_the_next_line() {
    let others = opened(&[], (360.0, 1_200.0));
    let buttons = [FOUND_THE_OWN_GROUP, FOUND_AN_ORGANIZATION, ENTER_A_CODE]
        .map(|label| place(&others, label));
    let [own, organization, code] = buttons;
    assert_eq!(organization.y.to_bits(), own.y.to_bits());
    assert_eq!(code.x.to_bits(), own.x.to_bits());
    assert!(code.y >= own.y + own.height);
    let panel = whole_panel(&others);
    assert!(buttons.iter().all(|button| holds(panel, *button)));
}

pub fn with_the_terminal_colors((text, background): (&str, &str)) -> WorldWithOthers {
    let mut others = opened(&[AT_WORK, LAPTOP], WINDOW);
    let lines = format!(
        "set relay {NAME_OF_THE_RELAY}\nset terminal-foreground {text}\n\
         set terminal-background {background}"
    );
    others.saves_the_lines((&lines, Some(NAME_OF_THE_RELAY)));
    others.steps(5);
    others
}

pub const fn grey(level: u8) -> Color {
    opaque(level, level, level)
}

#[test]
fn the_colors_are_mixed_from_the_text_and_the_background_of_the_terminals() {
    let mut others = with_the_terminal_colors(("#000000", "#ffffff"));
    let (surface, _, color_of_the_surface) = surface_under(&others, place(&others, AT_WORK));
    let edges = [place(&others, CLOSE), surface].map(|area| edge_at(&others, area).unwrap().1);
    assert_eq!(edges, [grey(0xcc); 2]);
    assert_eq!(lines_on(&others, surface), [grey(0xcc)]);
    assert_eq!(color_of_the_surface, grey(0xf7));
    let chosen = color_inside(&others, place(&others, THIS_COMPUTER));
    assert_eq!(chosen, Some(grey(0xe6)));
    for text in [
        &digits_of_this_computer(&others),
        "중계 서버 relay.example.org",
    ] {
        let color = words_of(&others, text).color;
        assert_eq!(color, grey(0x40), "{text}");
    }

    others.press(FOUND_AN_ORGANIZATION);
    others.steps(2);
    let field = elements_of_the_panel(&others)[2].1;
    assert_eq!(edge_at(&others, field).unwrap().1, grey(0xcc));
}

#[test]
fn a_sentence_of_a_row_is_quiet_and_a_typed_code_is_not() {
    let mut others = with_the_terminal_colors(("#000000", "#ffffff"));
    administers_places_approved(&mut others, &[70]);
    let sentence = "30일 안에 자리가 끝나는 기기가 1대 있어요";
    assert_eq!(words_of(&others, sentence).color, grey(0x40));
    others.press(ENTER_A_CODE);
    others.world.type_text("123");
    others.steps(2);
    let typed = field(&others.world).unwrap();
    assert_eq!((typed.before.as_str(), typed.color), ("123", grey(0)));
}

#[test]
fn what_supports_a_name_can_be_read_in_both_appearances() {
    let mut others = opened(&[AT_WORK], WINDOW);
    for appearance in [Appearance::Dark, Appearance::Light] {
        others
            .world
            .change_the_window(|window| window.appearance = appearance);
        others.steps(2);
        let digits = words_of(&others, &digits_of_this_computer(&others)).color;
        let chosen = color_inside(&others, place(&others, THIS_COMPUTER)).unwrap();
        assert!(contrast_of(digits, chosen) >= LEAST_CONTRAST);
        assert_ne!(digits, words_of(&others, THIS_COMPUTER).color);
    }
}

#[test]
fn a_mix_that_cannot_be_read_gives_way_to_the_color_of_the_text() {
    for (text, level) in [("#767676", 0x76), ("#404040", 0x40)] {
        let others = with_the_terminal_colors((text, "#ffffff"));
        let digits = words_of(&others, &digits_of_this_computer(&others));
        assert_eq!(digits.color, grey(level));
    }
}

#[test]
fn digits_that_a_person_compares_have_the_color_of_the_text() {
    let mut others = opened(&[AT_WORK], WINDOW);
    others.press(ENTER_A_CODE);
    others.steps(2);
    let elements = elements_of_the_panel(&others);
    let shown = elements
        .iter()
        .find(|(label, _)| label.starts_with("이 컴퓨터의 숫자: "));
    let digits = words_of(&others, &shown.unwrap().0);
    let title = words_of(&others, ENTER_A_CODE);
    assert_eq!(digits.color, title.color);
    assert_eq!(digits.look.size.to_bits(), 13.0f32.to_bits());
}
