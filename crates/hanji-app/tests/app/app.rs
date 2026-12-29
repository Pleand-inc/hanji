#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_app::app::{App, Deed};
use hanji_app::drawing::scene::place_of_the_notice;
use hanji_app::drawing::screen::Cursor;
use hanji_app::notices::LastingState;
use hanji_app::without_a_holder::{NUMBER_OF_THE_BUTTON, Places, Reason};
use hanji_configuration::description::Description;
use hanji_configuration::description::FontOptions;
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::{
    Answer, Appearance, Button, Metrics, Modifiers, Mouse, MousePhase, Told, WindowState,
};
use hanji_configuration::terminal::colors::{Appearances, Colors, Rgb};

use crate::world::{
    BACKGROUND, CELL, TEXT, colors, cursor_at, letters_in, metrics, situation,
    terminal_with_the_cursor, window,
};

const DARK_BACKGROUND: Rgb = Rgb::new(1, 2, 3);
const NOT_SAVED: &str = "탭을 저장하지 못했어요";

fn description() -> Description {
    Description {
        appearances: Appearances {
            light: colors(),
            dark: Colors {
                background: DARK_BACKGROUND,
                ..colors()
            },
            opacity: 1.0,
            bold_is_bright: false,
        },
        ..Description::default()
    }
}

fn picture_in(orders: Vec<Order>) -> Option<(u32, Picture)> {
    orders.into_iter().find_map(|order| {
        if let Order::Draw { number, picture } = order {
            Some((number, picture))
        } else {
            None
        }
    })
}

fn texts_in(picture: &Picture) -> Vec<&str> {
    picture
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Label { text, .. } = item {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect()
}

fn next_picture(app: &mut App, now: Instant) -> Option<Picture> {
    let (number, picture) = picture_in(app.orders_due(now))?;
    app.take(
        Told::Drawn(Answer {
            number,
            is_done: true,
        }),
        now,
    );
    Some(picture)
}

fn app_with_its_cells(now: Instant) -> App {
    let mut app = App::from(now);
    app.describe(description());
    app.take(Told::Window(window()), now);
    app.orders_due(now);
    app.take(Told::Metrics(metrics(1)), now);
    app
}

fn app_with_a_terminal(now: Instant) -> App {
    let mut app = app_with_its_cells(now);
    app.scene.terminals = vec![terminal_with_the_cursor("a", cursor_at(0))];
    app
}

fn click_at(app: &mut App, point: Point) -> Vec<Deed> {
    [MousePhase::Press, MousePhase::Release]
        .into_iter()
        .flat_map(|phase| {
            let mouse = Mouse {
                phase,
                button: Button::Left,
                clicks: 1,
                modifiers: Modifiers(0),
                point,
                milliseconds: 0,
            };
            app.take(Told::Mouse(mouse), Instant::now())
        })
        .collect()
}

fn point_in_the_button() -> Point {
    Places::within(Area::at_the_origin(window().size), 1.25).point_in_the_button()
}

#[test]
fn the_first_state_is_answered_with_the_fonts_and_their_cells_with_a_picture() {
    let now = Instant::now();
    let mut app = App::from(now);
    app.holder_was_not_reached(Reason::ProgramMissing);
    assert_eq!(app.orders_due(now), []);
    app.take(Told::Window(window()), now);
    let orders = app.orders_due(now);
    assert!(matches!(orders.as_slice(), [Order::UseFonts(_)]));
    app.take(Told::Metrics(metrics(1)), now);
    let picture = next_picture(&mut app, now).unwrap();
    assert_eq!(
        texts_in(&picture),
        [
            "앱에 필요한 파일이 없어요.",
            "hanji를 다시 설치해 주세요",
            "다시 시도",
        ]
    );
}

#[test]
fn nothing_is_told_while_nothing_changes() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    assert!(next_picture(&mut app, now).is_some());
    let a_minute_later = now + Duration::from_secs(60);
    assert_eq!(app.next_change(now), None);
    assert_eq!(app.orders_due(a_minute_later), []);
}

#[test]
fn a_picture_that_waited_holds_the_latest_state() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    let (number, _) = picture_in(app.orders_due(now)).unwrap();
    for text in ["b", "c"] {
        app.scene.terminals = vec![terminal_with_the_cursor(text, cursor_at(0))];
        assert_eq!(picture_in(app.orders_due(now)), None);
    }
    let is_done = true;
    app.take(Told::Drawn(Answer { number, is_done }), now);
    let expected = app.scene.picture(&situation(), None);
    assert_eq!(next_picture(&mut app, now), Some(expected));
}

#[test]
fn the_colors_follow_the_appearance() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    let light = next_picture(&mut app, now).unwrap();
    assert_eq!(light.base, BACKGROUND.opaque());
    let dark = WindowState {
        appearance: Appearance::Dark,
        ..window()
    };
    app.take(Told::Window(dark), now);
    let picture = next_picture(&mut app, now).unwrap();
    assert_eq!(picture.base, DARK_BACKGROUND.opaque());
}

#[test]
fn the_opacity_applies_to_the_base_and_not_to_a_notice() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    app.describe(Description {
        appearances: Appearances {
            opacity: 0.78,
            ..description().appearances
        },
        ..description()
    });
    app.orders_due(now);
    app.take(Told::Metrics(metrics(2)), now);
    app.notices
        .tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    let picture = next_picture(&mut app, now).unwrap();
    assert_eq!(picture.base.alpha, 199);
    let lowest_row = place_of_the_notice(window().size, &situation().grid);
    assert_eq!(
        lowest_row,
        Area {
            x: 0.0,
            y: 580.0,
            width: 800.0,
            height: CELL.height,
        }
    );
    let fill = Item::Fill {
        area: lowest_row,
        radius: 0.0,
        color: TEXT.opaque(),
    };
    assert!(picture.items.contains(&fill));
    assert_eq!(texts_in(&picture), [NOT_SAVED]);
}

#[test]
fn a_new_scale_gives_no_picture_before_its_cells_came() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    next_picture(&mut app, now);
    let at_the_scale_1 = WindowState {
        scale: 1.0,
        ..window()
    };
    app.take(Told::Window(at_the_scale_1), now);
    assert_eq!(next_picture(&mut app, now), None);
    let cells = Metrics {
        width_in_pixels: 10,
        height_in_pixels: 20,
        ..metrics(1)
    };
    app.take(Told::Metrics(cells), now);
    app.scene.terminals = vec![terminal_with_the_cursor("b", cursor_at(0))];
    assert!(next_picture(&mut app, now).is_some());
}

#[test]
fn a_hidden_window_gets_nothing_and_wakes_nobody() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    let blinking = Cursor {
        blinks: Some(true),
        ..cursor_at(0)
    };
    app.scene.terminals = vec![terminal_with_the_cursor("a", blinking)];
    next_picture(&mut app, now);
    assert!(app.next_change(now).is_some());
    let hidden = WindowState {
        is_visible: false,
        ..window()
    };
    app.take(Told::Window(hidden), now);
    app.scene.terminals = vec![terminal_with_the_cursor("b", blinking)];
    assert_eq!(app.orders_due(now), []);
    assert_eq!(app.next_change(now), None);
    app.take(Told::Window(window()), now);
    let expected = app.scene.picture(&situation(), None);
    assert_eq!(next_picture(&mut app, now), Some(expected));
}

#[test]
fn a_missing_font_is_told_in_a_notice_that_leaves() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    app.describe(Description {
        fonts: FontOptions {
            families: vec!["Hack".to_owned()],
            size: None,
        },
        ..description()
    });
    app.orders_due(now);
    app.take(Told::Metrics(metrics(2)), now);
    let notice = "Hack 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요";
    let picture = next_picture(&mut app, now).unwrap();
    assert_eq!(texts_in(&picture), [notice]);
    let letters = letters_in(&picture.items);
    assert_ne!(letters, []);
    let later = now + Duration::from_secs(6);
    assert_eq!(app.next_change(now), Some(later));
    let orders = app.orders_due(later);
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::UseFonts(_)))
    );
    let (_, picture) = picture_in(orders).unwrap();
    assert_eq!(texts_in(&picture), [""; 0]);
    assert_eq!(letters_in(&picture.items), letters);
}

#[test]
fn a_click_on_a_notice_takes_it_away_and_does_nothing_else() {
    let now = Instant::now();
    let mut app = app_with_its_cells(now);
    app.holder_was_not_reached(Reason::HolderNotStarted);
    let is_over_the_button = WindowState {
        size: Size {
            width: 800.0,
            height: 60.0,
        },
        ..window()
    };
    app.take(Told::Window(is_over_the_button), now);
    app.notices
        .tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    let places = Places::within(Area::at_the_origin(is_over_the_button.size), 1.25);
    let Point { x, .. } = places.point_in_the_button();
    let in_the_notice = Point { x, y: 59.0 };
    assert_eq!(click_at(&mut app, in_the_notice), []);
    assert_eq!(app.notices.shown(now), None);
}

#[test]
fn a_click_on_the_button_or_a_press_of_voice_over_tries_the_holder_once() {
    let now = Instant::now();
    let pressed = || Told::Pressed(NUMBER_OF_THE_BUTTON);
    let mut app = app_with_its_cells(now);
    app.holder_was_not_reached(Reason::HolderNotStarted);
    assert_eq!(
        click_at(&mut app, point_in_the_button()),
        [Deed::TryTheHolder]
    );
    assert_eq!(app.take(pressed(), now), []);
    app.holder_was_not_reached(Reason::HolderSwitchedOff);
    let picture = next_picture(&mut app, now).unwrap();
    assert_eq!(texts_in(&picture).first(), Some(&"hanji가 꺼져 있어요."));
    assert_eq!(app.take(pressed(), now), [Deed::TryTheHolder]);
}

#[test]
fn a_press_in_a_window_that_is_not_active_is_dropped() {
    let now = Instant::now();
    let mut app = app_with_its_cells(now);
    app.holder_was_not_reached(Reason::HolderNotStarted);
    let inactive = WindowState {
        is_active: false,
        ..window()
    };
    app.take(Told::Window(inactive), now);
    assert_eq!(click_at(&mut app, point_in_the_button()), []);
}

#[test]
fn a_second_start_shows_the_window() {
    let now = Instant::now();
    let mut app = app_with_its_cells(now);
    let started_again = Told::StartedAgain {
        with_the_default_configuration: false,
    };
    assert_eq!(
        app.take(started_again, now),
        [Deed::Tell(Order::Act(Act::ShowTheWindow))]
    );
}

#[test]
fn a_picture_that_was_not_written_lets_the_next_one_go() {
    let now = Instant::now();
    let mut app = app_with_a_terminal(now);
    let (number, _) = picture_in(app.orders_due(now)).unwrap();
    app.picture_was_not_written(number);
    assert_eq!(picture_in(app.orders_due(now)), None);
    app.scene.terminals = vec![terminal_with_the_cursor("b", cursor_at(0))];
    assert!(picture_in(app.orders_due(now)).is_some());
}
