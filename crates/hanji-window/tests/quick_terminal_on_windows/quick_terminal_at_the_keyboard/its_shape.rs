#![cfg(test)]

use std::fs;

use hanji_configuration::pipe::told::{Button, MousePhase, Told};
use winsafe::{HWND, POINT, SetCursorPos};

use super::held_keys::alone_with_the_key;
use super::its_app::ItsApp;
use super::{
    CORNER_BELOW_THE_QUICK_TERMINAL, PLACE_IN_THE_WINDOW, SIZE_OF_A_WINDOW, main_window,
    show_by_the_key, shown_quick_terminal,
};
use crate::buttons::click;
use crate::orders::{have_the_app_send, send_the_bytes};
use crate::shapes::{ARROW, HAND, TEXT, order_to_show, until_it_stands_under_the_pointer};
use crate::stage::Stage;

fn point_at_the_picture_of(window: &HWND) {
    let (x, y) = PLACE_IN_THE_WINDOW;
    let place = window.ClientToScreen(POINT { x, y }).unwrap();
    SetCursorPos(place.x, place.y).unwrap();
}

fn with_its_app(name: &str, test: impl FnOnce((&HWND, &ItsApp), &Stage)) {
    alone_with_the_key(name, |stage| {
        let app = ItsApp::started_by_the_key(stage);
        let shown = shown_quick_terminal(stage).unwrap();
        test((&shown, &app), stage);
    });
}

#[test]
fn each_of_the_two_windows_shows_the_shape_of_its_own_app() {
    with_its_app("quick-shape-of-two", |(quick_terminal, app), stage| {
        let main_window = main_window(stage);
        main_window
            .MoveWindow(CORNER_BELOW_THE_QUICK_TERMINAL, SIZE_OF_A_WINDOW, true)
            .unwrap();
        for window in [&main_window, quick_terminal] {
            point_at_the_picture_of(window);
            until_it_stands_under_the_pointer(ARROW);
        }

        send_the_bytes(stage, &order_to_show(HAND));
        have_the_app_send(&app.folder, &order_to_show(TEXT));
        for _ in 0..2 {
            point_at_the_picture_of(&main_window);
            until_it_stands_under_the_pointer(HAND);
            point_at_the_picture_of(quick_terminal);
            until_it_stands_under_the_pointer(TEXT);
        }
    });
}

#[test]
fn another_app_of_the_quick_terminal_begins_with_the_arrow() {
    with_its_app("quick-shape-again", |(quick_terminal, app), stage| {
        have_the_app_send(&app.folder, &order_to_show(HAND));
        point_at_the_picture_of(quick_terminal);
        until_it_stands_under_the_pointer(HAND);
        app.ends_and_another_starts(stage);
        until_it_stands_under_the_pointer(ARROW);
    });
}

#[test]
fn the_text_on_a_missing_app_has_the_arrow_after_an_app_that_gave_the_hand() {
    with_its_app("quick-shape-missing", |(quick_terminal, app), stage| {
        have_the_app_send(&app.folder, &order_to_show(HAND));
        point_at_the_picture_of(quick_terminal);
        until_it_stands_under_the_pointer(HAND);
        app.ends(stage);
        let programs = stage.folder.join("programs");
        fs::rename(
            programs.join("hanji-app.exe"),
            programs.join("put-away.exe"),
        )
        .unwrap();
        show_by_the_key(stage);
        until_it_stands_under_the_pointer(ARROW);
    });
}

#[test]
fn a_press_under_the_hand_is_told_to_its_app() {
    with_its_app("quick-shape-press", |(quick_terminal, app), _| {
        have_the_app_send(&app.folder, &order_to_show(HAND));
        point_at_the_picture_of(quick_terminal);
        until_it_stands_under_the_pointer(HAND);
        click(Button::Left);
        for phase in [MousePhase::Press, MousePhase::Release] {
            assert!(
                app.is_told(|told| { matches!(told, Told::Mouse(mouse) if mouse.phase == phase) })
            );
        }
    });
}
