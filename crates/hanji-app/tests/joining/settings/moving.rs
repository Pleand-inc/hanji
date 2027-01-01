#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Appearance, Button, Key, Modifier, Mouse, MousePhase, Told};
use hanji_protocol::answer::{Records, Refusal, WouldStop};
use hanji_protocol::holder::FromHolder;

use super::shown::{
    READS_AGAIN, are_open, chosen_in, opened_with, press_the_key_of_the_settings, shown_in,
    started_with,
};
use crate::as_shipped::{click_the_button, middle_of};
use crate::configurations::save;
use crate::drawn::last_picture;
use crate::pressed_keys::{
    DOWN, ENTER, ESCAPE, LEFT, RIGHT, TAB, UP, command, letter, named, released, repeated, with,
};
use crate::world::{World, tabs};

const ROOM_FOR_THE_LINE: f32 = 4.0;
const THICKNESS_OF_THE_LINE: f32 = 2.0;
pub const ACCENT: Color = Color {
    red: 0x2F,
    green: 0x6B,
    blue: 0xDB,
    alpha: 255,
};
const ACCENT_OF_THE_DARK: Color = Color {
    red: 0x6F,
    green: 0x9C,
    blue: 0xF3,
    alpha: 255,
};
const CLOSE: &str = "닫기";
const FOLDER: &str = "시작 폴더, ~/";
const LAST: &str = "설정 파일, init.scm";
const LOW_WINDOW: f32 = 600.0;
const FOREGROUND_OF_THE_TERMINALS: Color = Color {
    red: 0x1D,
    green: 0x1D,
    blue: 0x1F,
    alpha: 255,
};
const SETTINGS_OF_THE_PERSON: (&str, &str) = (
    "init.scm",
    "(define-part :settings
       (lambda (view options)
         (column (row :height 20 :label \"하나\" :on-click '(new-tab)))))",
);

fn line_drawn_by(item: &Item) -> Option<(Area, Color)> {
    if let Item::Outline {
        area,
        color,
        thickness,
        ..
    } = item
        && thickness.total_cmp(&THICKNESS_OF_THE_LINE).is_eq()
    {
        Some((*area, *color))
    } else {
        None
    }
}

pub fn line_of_the_keys(world: &World) -> Option<(Area, Color)> {
    let items = last_picture(world).items.iter();
    let lines: Vec<(Area, Color)> = items.filter_map(line_drawn_by).collect();
    assert!(lines.len() <= 1, "{lines:?}");
    lines.first().copied()
}

fn is_the_line_seen_whole(world: &World) -> bool {
    let items = &last_picture(world).items;
    let pairs = items.iter().zip(items.iter().skip(1));
    pairs
        .filter_map(|(before, item)| Some((before, line_drawn_by(item)?)))
        .any(|(before, (line, _))| {
            matches!(before, Item::Clip(seen)
                if seen.y <= line.y && line.y + line.height <= seen.y + seen.height)
        })
}

pub fn reached_in(world: &World) -> Option<&str> {
    let (line, _) = line_of_the_keys(world)?;
    let place = Point {
        x: line.x + ROOM_FOR_THE_LINE,
        y: line.y + ROOM_FOR_THE_LINE,
    };
    let is_at = |one: f32, other: f32| (one - other).abs() < 0.01;
    let mut elements = world.elements().iter();
    elements
        .find(|held| {
            held.kind == ElementKind::Button
                && is_at(held.area.x, place.x)
                && is_at(held.area.y, place.y)
        })
        .map(|held| held.label.as_str())
}

fn back() -> Key {
    with(named(TAB), &[Modifier::Shift])
}

fn goes_to(world: &mut World, label: &str) {
    for _ in world.elements().to_vec() {
        if reached_in(world) == Some(label) {
            return;
        }
        world.press_and_let_go(named(TAB));
    }
    panic!("no step leads to {label}");
}

fn places_in(world: &World) -> Vec<String> {
    let buttons = world.elements().iter();
    buttons
        .filter(|held| held.kind == ElementKind::Button)
        .map(|held| held.label.clone())
        .skip_while(|label| label != CLOSE)
        .collect()
}

#[test]
fn tab_goes_through_each_place_and_around() {
    let mut world = opened_with(tabs(1), &[]);
    let places = places_in(&world);
    assert_eq!(line_of_the_keys(&world), None);

    for place in places.iter().chain([&places[0]]) {
        world.press_and_let_go(named(TAB));
        assert_eq!(reached_in(&world), Some(place.as_str()));
    }
    for place in places.iter().rev() {
        world.press_and_let_go(back());
        assert_eq!(reached_in(&world), Some(place.as_str()));
    }
}

#[test]
fn the_first_step_back_goes_to_the_last_place_in_the_colour_of_the_accent() {
    let mut world = opened_with(tabs(1), &[]);
    let before = world.elements().to_vec();
    world.press_and_let_go(back());
    assert_eq!(world.elements(), before);
    assert_eq!(reached_in(&world), Some(LAST));
    assert_eq!(
        line_of_the_keys(&world).map(|(_, color)| color),
        Some(ACCENT)
    );
}

#[test]
fn the_line_has_the_accent_of_the_dark_appearance() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.appearance = Appearance::Dark);
    world.press_and_let_go(named(TAB));
    let line = line_of_the_keys(&world).map(|(_, color)| color);
    assert_eq!(line, Some(ACCENT_OF_THE_DARK));
}

#[test]
fn nothing_that_the_settings_show_lies_over_the_line() {
    let mut world = opened_with(tabs(1), &[]);
    goes_to(&mut world, "커서 모양, 막대");
    let (line, _) = line_of_the_keys(&world).unwrap();
    let items = last_picture(&world).items.iter();
    let meets_the_line = |item: &&Item| matches!(item, Item::Fill { area, .. } | Item::Label { area, .. } if area.meets(line));
    let after_it = items.skip_while(|item| line_drawn_by(item).is_none());
    assert_eq!(after_it.filter(meets_the_line).count(), 0);
}

#[test]
fn a_part_that_names_no_colour_for_the_line_has_it_in_that_of_the_terminals() {
    let mut world = started_with(tabs(1), &[SETTINGS_OF_THE_PERSON]);
    press_the_key_of_the_settings(&mut world);
    world.press_and_let_go(named(TAB));
    let line = line_of_the_keys(&world).map(|(_, color)| color);
    assert_eq!(line, Some(FOREGROUND_OF_THE_TERMINALS));
}

#[test]
fn the_arrows_go_between_the_rows_and_along_a_row() {
    let mut world = opened_with(tabs(1), &[]);
    let chosen = "커서 모양, 네모, 고름";
    goes_to(&mut world, chosen);
    for (arrow, place) in [
        (RIGHT, "커서 모양, 막대"),
        (RIGHT, "커서 모양, 밑줄"),
        (RIGHT, "커서 모양, 밑줄"),
        (LEFT, "커서 모양, 막대"),
        (LEFT, chosen),
        (LEFT, chosen),
        (DOWN, "커서 깜빡임, 끔"),
        (UP, "커서 모양, 밑줄"),
    ] {
        world.press_and_let_go(named(arrow));
        assert_eq!(reached_in(&world), Some(place));
    }
}

#[test]
fn space_and_enter_press_the_place_and_the_line_stays_there() {
    let mut world = opened_with(tabs(1), &[]);
    goes_to(&mut world, "최대화해서 열기, 끔");
    for (key, after) in [(letter(" "), "켬"), (named(ENTER), "끔")] {
        world.press_and_let_go(key);
        assert_eq!(chosen_in(&world, "최대화해서 열기").as_deref(), Some(after));
        let place = format!("최대화해서 열기, {after}");
        assert_eq!(reached_in(&world), Some(place.as_str()));
    }
    assert_eq!(world.holder.typed_into(10), b"");
}

#[test]
fn space_and_enter_press_nothing_before_a_step() {
    let mut world = opened_with(tabs(1), &[]);
    let before = world.elements().to_vec();
    for key in [letter(" "), named(ENTER)] {
        world.press_and_let_go(key);
    }
    assert!(are_open(&world));
    assert_eq!(world.elements(), before);
}

#[test]
fn space_and_enter_with_shift_press_nothing() {
    let mut world = opened_with(tabs(1), &[]);
    let switch = "최대화해서 열기, 끔";
    goes_to(&mut world, switch);
    for key in [letter(" "), named(ENTER)] {
        world.press_and_let_go(with(key, &[Modifier::Shift]));
        assert_eq!(reached_in(&world), Some(switch));
    }
}

#[test]
fn a_held_key_goes_on_stepping_and_presses_once() {
    let mut world = opened_with(tabs(1), &[]);
    world.press(named(TAB));
    world.press(repeated(named(TAB)));
    world.press(released(named(TAB)));
    assert_eq!(reached_in(&world), Some(FOLDER));

    goes_to(&mut world, "글자 크기 크게");
    for (key, size) in [(letter(" "), "15"), (named(ENTER), "16")] {
        world.press(key.clone());
        world.press(repeated(key.clone()));
        world.press(released(key));
        assert_eq!(shown_in(&world, "글자 크기")[1], size);
    }
}

#[test]
fn a_held_arrow_and_a_held_step_back_go_on_stepping() {
    let mut world = opened_with(tabs(1), &[]);
    let chosen = "커서 모양, 네모, 고름";
    goes_to(&mut world, chosen);
    for (key, place) in [(named(RIGHT), "커서 모양, 밑줄"), (back(), chosen)] {
        world.press(key.clone());
        world.press(repeated(key.clone()));
        world.press(released(key));
        assert_eq!(reached_in(&world), Some(place));
    }
}

#[test]
fn a_click_and_the_end_of_the_settings_take_the_line_away() {
    let mut world = opened_with(tabs(1), &[]);
    goes_to(&mut world, FOLDER);
    click_the_button(&mut world, "커서 모양, 막대");
    assert_eq!(line_of_the_keys(&world), None);

    world.press_and_let_go(named(TAB));
    assert_eq!(reached_in(&world), Some(CLOSE));
    for _ in 0..2 {
        press_the_key_of_the_settings(&mut world);
    }
    assert!(are_open(&world));
    assert_eq!(line_of_the_keys(&world), None);
}

#[test]
fn a_press_beside_the_places_or_of_the_right_button_takes_the_line_away() {
    let mut world = opened_with(tabs(1), &[]);
    let elements = world.elements().iter();
    let close = elements.clone().find(|held| held.label == CLOSE).unwrap();
    let on_a_place = middle_of(close.area);
    let beside = Point {
        x: close.area.x - 2.0 * ROOM_FOR_THE_LINE,
        ..on_a_place
    };
    for (button, point) in [(Button::Left, beside), (Button::Right, on_a_place)] {
        world.press_and_let_go(named(TAB));
        assert!(line_of_the_keys(&world).is_some());
        for phase in [MousePhase::Press, MousePhase::Release] {
            let mouse = world.mouse((phase, 1), point);
            world.tell(Told::Mouse(Mouse { button, ..mouse }));
        }
        assert!(are_open(&world));
        assert_eq!(line_of_the_keys(&world), None);
    }
}

#[test]
fn the_line_stays_at_its_number_when_another_setting_comes_there() {
    let sets = |option: &str| format!("{READS_AGAIN}\n(set-options! {option} #t)");
    let before = sets(":cursor-blink");
    let mut world = opened_with(tabs(1), &[("init.scm", before.as_str())]);
    goes_to(&mut world, "굵은 글자 밝게, 끔");
    save(&mut world, &sets(":bright-bold"));
    assert_eq!(reached_in(&world), Some("커서 깜빡임, 끔"));
}

#[test]
fn a_question_hides_the_line_and_has_the_keys_until_it_is_answered() {
    let mut world = started_with(tabs(1), &[]);
    world.press_and_let_go(command("w"));
    press_the_key_of_the_settings(&mut world);
    goes_to(&mut world, FOLDER);
    world.press(named(TAB));
    let reached = reached_in(&world).map(str::to_owned);
    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    world.settle();
    assert_eq!(line_of_the_keys(&world), None);

    world.press(repeated(named(TAB)));
    world.press_and_let_go(named(DOWN));
    world.press_and_let_go(named(ESCAPE));
    assert!(are_open(&world));
    assert_eq!(reached_in(&world), reached.as_deref());
}

#[test]
fn the_settings_scroll_to_the_place_that_the_keys_reached() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = LOW_WINDOW);
    assert!(!world.labels().contains(&LAST));

    world.tell_at_once(vec![Told::Key(back()), Told::Key(released(back()))]);
    assert_eq!(reached_in(&world), Some(LAST));
    assert!(is_the_line_seen_whole(&world));

    while reached_in(&world) != Some(CLOSE) {
        let before = reached_in(&world).map(str::to_owned);
        world.press_and_let_go(named(UP));
        assert_ne!(reached_in(&world), before.as_deref());
        assert!(is_the_line_seen_whole(&world));
    }
}

#[test]
fn space_brings_a_switch_back_that_the_wheel_turned_out_of_view() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = LOW_WINDOW);
    goes_to(&mut world, "최대화해서 열기, 끔");
    let (line, _) = line_of_the_keys(&world).unwrap();
    world.turn_the_wheel(-100.0, (middle_of(line), &[]));
    assert!(!is_the_line_seen_whole(&world));

    world.press_and_let_go(letter(" "));
    assert_eq!(reached_in(&world), Some("최대화해서 열기, 켬"));
    assert!(is_the_line_seen_whole(&world));
}

#[test]
fn a_notice_at_the_lower_end_lies_over_the_last_place() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = LOW_WINDOW);
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    world.press_and_let_go(back());
    assert_eq!(reached_in(&world), Some(LAST));
    assert!(is_the_line_seen_whole(&world));
    assert!(world.notice().is_some());
}

#[test]
fn a_step_to_a_place_in_view_scrolls_nothing() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = LOW_WINDOW);
    let before = world.elements().to_vec();
    for _ in 0..3 {
        world.press_and_let_go(named(TAB));
        assert_eq!(world.elements(), before);
    }
}

#[test]
fn steps_that_come_at_once_are_all_taken_while_the_settings_scroll() {
    let mut world = opened_with(tabs(1), &[]);
    let places = places_in(&world);
    world.change_the_window(|window| window.size.height = LOW_WINDOW);
    let steps = (0..places.len()).map(|_| Told::Key(named(TAB))).collect();
    world.tell_at_once(steps);
    assert_eq!(reached_in(&world), places.last().map(String::as_str));
}

#[test]
fn a_key_with_another_modifier_is_no_step() {
    let mut world = opened_with(tabs(1), &[]);
    for key in [
        with(named(TAB), &[Modifier::Control]),
        with(named(TAB), &[Modifier::Command]),
        with(named(TAB), &[Modifier::Option, Modifier::Shift]),
        with(named(DOWN), &[Modifier::Shift]),
        with(named(DOWN), &[Modifier::Control]),
        with(named(DOWN), &[Modifier::Option]),
        with(named(DOWN), &[Modifier::Command]),
    ] {
        world.press_and_let_go(key);
        assert_eq!(line_of_the_keys(&world), None);
    }
}

fn corner_of_the_last_menu(world: &World) -> Option<Point> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::OpenAMenu { point, .. } = order {
            Some(*point)
        } else {
            None
        }
    })
}

const OFFERS_A_MENU: (&str, &str) = (
    "init.scm",
    "(define-command 'offer (lambda () (show-menu (list (list \"a\" 'new-tab)))))
     (bind-key \"cmd+g\" 'offer)",
);

fn at_the_row_of_the_fonts() -> (World, Point) {
    let mut world = opened_with(tabs(1), &[OFFERS_A_MENU]);
    goes_to(&mut world, "글꼴, Menlo");
    let (line, _) = line_of_the_keys(&world).unwrap();
    let under_the_row = Point {
        x: line.x + ROOM_FOR_THE_LINE,
        y: line.y + line.height - ROOM_FOR_THE_LINE,
    };
    (world, under_the_row)
}

#[test]
fn the_menu_of_the_fonts_opens_under_the_row_that_a_key_pressed() {
    let (mut world, under_the_row) = at_the_row_of_the_fonts();
    world.press_and_let_go(named(ENTER));
    world.tell(Told::TheFontsOfOneWidth(vec!["Menlo".to_owned()]));
    assert_eq!(corner_of_the_last_menu(&world), Some(under_the_row));
}

#[test]
fn the_menu_of_a_bound_key_opens_under_the_reached_place() {
    let (mut world, under_the_row) = at_the_row_of_the_fonts();
    world.press_and_let_go(command("g"));
    assert_eq!(corner_of_the_last_menu(&world), Some(under_the_row));
}
