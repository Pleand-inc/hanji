#![cfg(test)]

use hanji_app::mouse::{Happened, MouseEvent};
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{
    Button, Modifier, Modifiers, Mouse, MousePhase, Told, Wheel, WheelUnit,
};
use hanji_protocol::screen::{Mode, Modes, MouseReports};
use hanji_protocol::viewer::FromViewer;

use crate::world::{World, cell, modes, row_of_the_list, tab, tabs, with_a_drawer};

const CSI: &str = "\u{1B}[";
const SHIFT: &[Modifier] = &[Modifier::Shift];

fn reporting(mouse: MouseReports) -> Modes {
    Modes {
        mouse,
        ..modes(&[Mode::MouseInTheSgrForm])
    }
}

fn reporting_in_the_old_form(mouse: MouseReports) -> Modes {
    Modes {
        mouse,
        ..modes(&[])
    }
}

fn with_modes(modes: Modes) -> World {
    let mut world = World::of(tabs(1));
    world.show(10, &["text", "of the", "program"]);
    world.use_modes(10, modes);
    world.forget();
    world
}

fn press_in_column_300_of_row_5(phase: MousePhase, modes: Modes) -> Option<Vec<u8>> {
    MouseEvent {
        happened: Happened::Button(phase, Button::Left),
        modifiers: Modifiers::default(),
        place: CellPlace {
            row: 4,
            column: 299,
        },
    }
    .bytes(modes)
}

#[test]
fn a_press_and_a_release_in_the_sgr_form_name_a_far_column() {
    let modes = reporting(MouseReports::Presses);
    let bytes = |phase| press_in_column_300_of_row_5(phase, modes).unwrap();
    assert_eq!(bytes(MousePhase::Press), b"\x1B[<0;300;5M");
    assert_eq!(bytes(MousePhase::Release), b"\x1B[<0;300;5m");
}

#[test]
fn the_old_form_names_no_column_past_its_limit() {
    let modes = reporting_in_the_old_form(MouseReports::Presses);
    for phase in [MousePhase::Press, MousePhase::Release] {
        assert_eq!(press_in_column_300_of_row_5(phase, modes), None);
    }
}

#[test]
fn a_click_in_the_old_form_ends_without_its_button() {
    let mut world = with_modes(reporting_in_the_old_form(MouseReports::Presses));
    world.click(1, (cell(1, 4), &[]));
    assert_eq!(
        world.holder.typed_into(10),
        b"\x1B[M\x20\x22\x25\x1B[M\x23\x22\x25"
    );
}

#[test]
fn a_program_gets_a_drag_only_when_it_asked_for_drags() {
    let cases = [
        (MouseReports::Presses, String::new()),
        (MouseReports::Drags, format!("{CSI}<32;3;5M")),
    ];
    for (asked, motion) in cases {
        let mut world = with_modes(reporting(asked));
        world.press_at(1, (cell(1, 4), &[]));
        world.drag_to((cell(2, 4), &[]));
        world.let_go_at(1, (cell(2, 4), &[]));
        assert_eq!(world.typed(10), format!("{CSI}<0;2;5M{motion}{CSI}<0;3;5m"));
    }
}

#[test]
fn a_program_gets_every_motion_that_it_asked_for() {
    let mut world = with_modes(reporting(MouseReports::AllMotion));
    world.move_to((cell(2, 4), &[]));
    assert_eq!(world.typed(10), format!("{CSI}<35;3;5M"));
}

#[test]
fn a_click_names_control_and_option() {
    let mut world = with_modes(reporting(MouseReports::Presses));
    for (held, number) in [(Modifier::Control, 16), (Modifier::Option, 8)] {
        world.click(1, (cell(1, 4), &[held]));
        assert_eq!(
            world.typed(10),
            format!("{CSI}<{number};2;5M{CSI}<{number};2;5m")
        );
    }
}

#[test]
fn a_program_gets_nothing_while_the_view_is_in_the_history() {
    let mut world = World::of(tabs(1));
    world.modes = reporting(MouseReports::Presses);
    world.write_numbered_rows(10, 200);
    world.turn_the_wheel(5.0, (cell(1, 4), SHIFT));
    world.forget();
    world.click(1, (cell(1, 4), &[]));
    world.turn_the_wheel(-2.0, (cell(1, 4), &[]));
    assert_eq!(world.typed(10), "");
    assert_eq!(world.rows_shown(0)[0], "row 197");
}

#[test]
fn a_drag_with_shift_selects_and_tells_the_program_nothing() {
    let mut world = with_modes(reporting(MouseReports::Drags));
    world.press_at(1, (cell(0, 0), SHIFT));
    world.drag_to((cell(3, 0), SHIFT));
    world.let_go_at(1, (cell(3, 0), SHIFT));
    assert_eq!(world.typed(10), "");
    assert_eq!(world.copied(), ["text"]);
}

#[test]
fn a_release_over_the_agent_list_goes_to_the_program_of_the_press() {
    let mut world = World::of(tabs(3));
    world.use_modes(10, reporting(MouseReports::Drags));
    world.forget();
    world.press_at(1, (cell(4, 0), &[]));
    for place in 0..3 {
        world.drag_to((row_of_the_list(place), &[]));
    }
    world.let_go_at(1, (row_of_the_list(2), &[]));
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(
        world.typed(10),
        format!("{CSI}<0;5;1M{CSI}<32;1;1M{CSI}<32;1;2M{CSI}<32;1;3M{CSI}<0;1;3m")
    );
}

#[test]
fn a_click_from_another_app_reaches_no_program_and_runs_no_command() {
    let mut world = with_modes(reporting(MouseReports::Presses));
    let on_the_tab_bar = Point { x: 20.0, y: 10.0 };
    for point in [cell(1, 4), on_the_tab_bar] {
        world.change_the_window(|window| window.is_active = false);
        world.press_at(1, (point, &[]));
        world.change_the_window(|window| window.is_active = true);
        world.let_go_at(1, (point, &[]));

        let press = world.mouse((MousePhase::PressThatActivates, 1), point);
        world.tell(Told::Mouse(press));
        world.let_go_at(1, (point, &[]));
    }
    assert_eq!(world.holder.typed_into(10), b"");
    let changes_a_tab = |message: &FromViewer| matches!(message, FromViewer::ChangeTabs(_));
    assert!(!world.holder.heard.iter().any(changes_a_tab));
}

#[test]
fn the_click_that_moves_the_focus_is_not_reported() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.use_modes(10, reporting(MouseReports::Presses));
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.forget();
    world.click(1, (cell(1, 4), &[]));
    assert_eq!(world.typed(10), "");
    assert!(world.session.app.scene.terminals[0].is_focused);
    world.click(1, (cell(1, 4), &[]));
    assert_eq!(world.typed(10), format!("{CSI}<0;2;5M{CSI}<0;2;5m"));
}

#[test]
fn the_wheel_scrolls_the_history_of_the_main_screen() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.forget();
    world.turn_the_wheel(3.0, (cell(1, 1), &[]));
    assert_eq!(world.rows_shown(0)[0], "row 197");
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_wheel_goes_to_a_program_that_asked_for_the_mouse_but_with_shift() {
    let mut world = World::of(tabs(1));
    world.modes = reporting(MouseReports::Presses);
    world.write_numbered_rows(10, 200);
    world.forget();
    world.turn_the_wheel(1.0, (cell(1, 2), &[]));
    assert_eq!(world.typed(10), format!("{CSI}<64;2;3M"));
    world.turn_the_wheel(3.0, (cell(1, 2), SHIFT));
    assert_eq!(world.typed(10), "");
    assert_eq!(world.rows_shown(0)[0], "row 197");
}

#[test]
fn the_wheel_sends_cursor_keys_to_an_alternate_screen_with_mode_1007() {
    let cases = [
        (
            modes(&[Mode::WheelSendsCursorKeys]),
            format!("{CSI}B{CSI}B"),
        ),
        (modes(&[]), String::new()),
    ];
    for (modes, sent) in cases {
        let mut world = World::of(tabs(1));
        world.use_the_alternate_screen(10, (modes, &["first"]));
        world.forget();
        world.turn_the_wheel(-2.0, (cell(1, 1), &[]));
        assert_eq!(world.typed(10), sent);
        assert_eq!(world.rows_shown(0)[0], "first");
    }
}

#[test]
fn the_wheel_scrolls_the_terminal_under_the_pointer_and_leaves_the_focus() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(11, &["drawer"]);
    world.write_numbered_rows(10, 200);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    let before = world.rows_shown(0);
    world.turn_the_wheel(3.0, (cell(1, 1), &[]));
    assert_ne!(world.rows_shown(0), before);
    assert_eq!(world.rows_shown(1)[0], "drawer");
    assert!(world.session.app.scene.terminals[1].is_focused);
}

#[test]
fn the_small_moves_of_a_trackpad_add_up_to_a_row() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    for _ in 0..15 {
        world.tell(Told::Wheel(Wheel {
            point: cell(1, 1),
            modifiers: Modifiers::default(),
            right: 0.0,
            down: 2.0,
            unit: WheelUnit::Points,
        }));
    }
    assert_eq!(world.rows_shown(0)[0], "row 199");
}

#[test]
fn another_button_switches_no_tab() {
    let mut world = World::of(tabs(2));
    for button in [Button::Right, Button::Middle] {
        for phase in [MousePhase::Press, MousePhase::Release] {
            let mouse = world.mouse((phase, 1), row_of_the_list(1));
            world.tell(Told::Mouse(Mouse { button, ..mouse }));
        }
    }
    assert_eq!(world.shown_tab(), Some(1));
}
